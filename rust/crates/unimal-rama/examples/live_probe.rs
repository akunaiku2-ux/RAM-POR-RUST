//! Probe **langsung** ke `https://rama.unimal.ac.id/cgi/oai2` (verifikasi BAB 4.3).
//!
//! Aturan yang dipatuhi:
//! - maksimal satu permintaan per endpoint, jeda `>= 1500 ms` (CORE-HC-08);
//! - **tidak pernah** meminta `metadataPrefix=rdf` (CORE-HC-02) — `MetadataPrefix`
//!   hanya punya dua varian sehingga permintaan itu tidak dapat dibentuk;
//! - keluaran **hanya agregat** (jumlah, boolean, spec set): judul, penulis, email, dan
//!   isi record tidak pernah dicetak maupun disimpan (CORE-HC-03).
//!
//! Jalankan di CI: `cargo run -p unimal-rama --example live_probe --locked`.

use std::time::Duration;

use unimal_model::MetadataSource;
use unimal_rama::client::{HttpTransport, MetadataPrefix, OaiRequest, OaiTransport, RAMA_OAI_BASE};
use unimal_rama::parser::{parse_oai_page, parse_sets_page};

const POLITE_DELAY: Duration = Duration::from_millis(1_500);

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let client = unimal_net::base_client()?;
    let transport = HttpTransport::new()?;

    // 1) Identify — hanya fakta protokol, tanpa data pribadi.
    let url = format!("{RAMA_OAI_BASE}?verb=Identify");
    let response = client.get(&url).send().await?;
    let status = response.status();
    let body = response.text().await?;
    println!("LIVE identify https_status={}", status.as_u16());
    println!("LIVE identify bytes={}", body.len());
    println!(
        "LIVE identify repository_name_ok={}",
        body.contains("RAMA Universitas Malikussaleh")
    );
    println!("LIVE identify eprints_ok={}", body.contains("EPrints"));
    println!(
        "LIVE identify protocol_2_0_ok={}",
        body.contains("<protocolVersion>2.0</protocolVersion>")
    );
    for field in ["granularity", "deletedRecord", "earliestDatestamp"] {
        let value = extract_tag(&body, field).unwrap_or_else(|| "-".to_owned());
        println!("LIVE identify {field}={value}");
    }

    // 2) ListMetadataFormats — uketd_dc & oai_dc wajib ada.
    tokio::time::sleep(POLITE_DELAY).await;
    let request = OaiRequest::list_metadata_formats(RAMA_OAI_BASE);
    let xml = transport.fetch(&request).await?;
    println!("LIVE metadata_formats body_nonempty={}", !xml.is_empty());
    for prefix in ["uketd_dc", "oai_dc"] {
        println!(
            "LIVE metadata_formats has_{prefix}={}",
            xml.contains(prefix)
        );
    }
    println!(
        "LIVE metadata_formats mentions_rdf={}",
        xml.contains(">rdf<") || xml.contains("metadataPrefix=\"rdf\"")
    );

    // 3) ListSets — pola hex setSpec masih berlaku.
    tokio::time::sleep(POLITE_DELAY).await;
    let request = OaiRequest::list_sets(RAMA_OAI_BASE);
    let xml = transport.fetch(&request).await?;
    let page = parse_sets_page(&xml)?;
    println!("LIVE list_sets count={}", page.sets.len());
    println!(
        "LIVE list_sets token_present={}",
        page.token.as_ref().is_some_and(|token| !token.is_empty())
    );
    let mut hex_like = 0_usize;
    let mut samples = Vec::new();
    for set in &page.sets {
        let spec = set.set_spec_raw.clone();
        if !spec.is_empty() && spec.chars().all(|ch| ch.is_ascii_hexdigit()) {
            hex_like += 1;
        }
        if samples.len() < 3 && !set.set_spec_decoded.is_empty() {
            samples.push(set.set_spec_decoded.clone());
        }
    }
    println!("LIVE list_sets hex_like={hex_like}/{}", page.sets.len());
    println!("LIVE list_sets decoded_sample={samples:?}");

    // 4) ListRecords halaman pertama dengan `uketd_dc` (format utama).
    tokio::time::sleep(POLITE_DELAY).await;
    let request = OaiRequest::list_records(RAMA_OAI_BASE, MetadataPrefix::UketdDc, None);
    let xml = transport.fetch(&request).await?;
    let page = parse_oai_page(&xml, MetadataSource::UketdDc, 2026)?;
    let attachments: usize = page
        .records
        .iter()
        .map(|record| record.attachments.len())
        .sum();
    let with_slot: usize = page
        .records
        .iter()
        .flat_map(|record| record.attachments.iter())
        .filter(|attachment| attachment.doc_slot.is_some())
        .count();
    println!("LIVE list_records bytes={}", xml.len());
    println!("LIVE list_records records={}", page.records.len());
    println!("LIVE list_records attachments={attachments}");
    println!("LIVE list_records attachments_with_slot={with_slot}");
    println!(
        "LIVE list_records token_present={}",
        page.token.as_ref().is_some_and(|token| !token.is_empty())
    );
    println!(
        "LIVE list_records error_code={}",
        page.error_code.clone().unwrap_or_else(|| "none".to_owned())
    );
    println!("LIVE list_records skipped={}", page.skipped_records.len());
    // 5) Fallback `oai_dc` pada data nyata (1 permintaan): pembuktian jalur cadangan.
    tokio::time::sleep(POLITE_DELAY).await;
    let request = OaiRequest::list_records(RAMA_OAI_BASE, MetadataPrefix::OaiDc, None);
    let xml = transport.fetch(&request).await?;
    let page = parse_oai_page(&xml, MetadataSource::OaiDc, 2026)?;
    let with_title = page
        .records
        .iter()
        .filter(|record| !record.title_clean.trim().is_empty())
        .count();
    let with_year = page
        .records
        .iter()
        .filter(|record| record.pub_year.is_some())
        .count();
    println!("LIVE oai_dc bytes={}", xml.len());
    println!("LIVE oai_dc records={}", page.records.len());
    println!("LIVE oai_dc with_title={with_title}");
    println!("LIVE oai_dc with_pub_year={with_year}");
    println!("LIVE oai_dc skipped={}", page.skipped_records.len());
    println!(
        "LIVE oai_dc error_code={}",
        page.error_code.clone().unwrap_or_else(|| "none".to_owned())
    );

    println!("LIVE done");
    Ok(())
}

/// Mengambil teks sebuah tag tanpa parser penuh (dipakai hanya untuk `Identify`).
fn extract_tag(body: &str, tag: &str) -> Option<String> {
    let open = format!("<{tag}>");
    let close = format!("</{tag}>");
    let start = body.find(&open)? + open.len();
    let end = body[start..].find(&close)? + start;
    Some(body[start..end].trim().to_owned())
}
