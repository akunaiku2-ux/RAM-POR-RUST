//! Penulisan dan pembacaan record RAMA.
//!
//! Aturan penting: `INSERT OR REPLACE` DILARANG pada `rama_records` karena
//! memicu `CASCADE` lampiran dan menghilangkan bookmark (CORE-HC-17).

use rusqlite::{Connection, OptionalExtension};
use unimal_model::{
    AccessRights, AttachmentCategory, AttachmentTier, Department, MetadataSource, Page, PersonName,
    RamaAttachment, RamaRecord, RamaSet, RamaStatistics, SearchFilters, SearchHit, SearchPage,
    StatusCode, Subject,
};

use crate::error::DbError;

/// Ringkasan hasil penulisan satu halaman OAI.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PageWriteOutcome {
    pub records_upserted: u32,
    pub deleted_upserted: u32,
    pub attachments_removed: Vec<String>,
}

/// Apakah `incoming` lebih baru atau sama dengan `stored` (format ISO8601 UTC).
#[must_use]
pub fn datestamp_not_older(incoming: &str, stored: &str) -> bool {
    incoming >= stored
}

/// Upsert katalog program studi (dipanggil sebelum menulis record karena FK).
pub fn upsert_department(conn: &Connection, dept: &Department) -> Result<(), DbError> {
    conn.execute(
        "INSERT INTO rama_departments (code, display_name, raw_value, record_count)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(code) DO UPDATE SET
             display_name = excluded.display_name,
             raw_value   = excluded.raw_value",
        rusqlite::params![
            dept.code,
            dept.display_name,
            dept.raw_value,
            dept.record_count
        ],
    )?;
    Ok(())
}

/// Menyegarkan `record_count` seluruh prodi dari isi tabel record.
pub fn refresh_department_counts(conn: &Connection) -> Result<(), DbError> {
    conn.execute(
        "UPDATE rama_departments SET record_count = (
            SELECT COUNT(*) FROM rama_records r
            WHERE r.prodi_code = rama_departments.code AND r.is_deleted = 0
        )",
        [],
    )?;
    Ok(())
}

fn authors_text(record: &RamaRecord) -> String {
    record
        .authors
        .iter()
        .map(|person| person.display.clone())
        .collect::<Vec<_>>()
        .join(" ")
}

fn advisors_text(record: &RamaRecord) -> String {
    let mut parts: Vec<String> = Vec::new();
    for advisor in &record.advisors {
        parts.push(advisor.display.clone());
        if let Some((left, right)) = advisor.display.split_once(',') {
            parts.push(format!("{} {}", right.trim(), left.trim()));
        }
    }
    parts.join(" ")
}

fn subjects_text(record: &RamaRecord) -> String {
    record
        .subjects
        .iter()
        .map(|subject| subject.label.clone())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Memastikan baris `rama_fts_map` ada lalu menulis ulang isi FTS.
pub fn index_record_fts(conn: &Connection, record: &RamaRecord) -> Result<(), DbError> {
    let docid: i64 = conn
        .query_row(
            "SELECT docid FROM rama_fts_map WHERE oai_identifier = ?1",
            rusqlite::params![record.oai_identifier],
            |row| row.get(0),
        )
        .optional()?
        .unwrap_or(0);
    let docid = if docid == 0 {
        conn.execute(
            "INSERT INTO rama_fts_map (oai_identifier) VALUES (?1)",
            rusqlite::params![record.oai_identifier],
        )?;
        conn.query_row(
            "SELECT docid FROM rama_fts_map WHERE oai_identifier = ?1",
            rusqlite::params![record.oai_identifier],
            |row| row.get(0),
        )?
    } else {
        docid
    };
    conn.execute(
        "DELETE FROM rama_fts WHERE rowid = ?1",
        rusqlite::params![docid],
    )?;
    conn.execute(
        "INSERT INTO rama_fts (rowid, oai_identifier, title_clean, abstract_clean, authors_text,
                               advisors_text, prodi_name, subjects_text)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        rusqlite::params![
            docid,
            record.oai_identifier,
            record.title_clean,
            record.abstract_clean.clone().unwrap_or_default(),
            authors_text(record),
            advisors_text(record),
            record.prodi_name.clone().unwrap_or_default(),
            subjects_text(record),
        ],
    )?;
    Ok(())
}

/// Menghapus record dari indeks FTS (dipakai untuk record terhapus).
pub fn remove_from_fts(conn: &Connection, oai_identifier: &str) -> Result<(), DbError> {
    let docid: Option<i64> = conn
        .query_row(
            "SELECT docid FROM rama_fts_map WHERE oai_identifier = ?1",
            rusqlite::params![oai_identifier],
            |row| row.get(0),
        )
        .optional()?;
    if let Some(docid) = docid {
        conn.execute(
            "DELETE FROM rama_fts WHERE rowid = ?1",
            rusqlite::params![docid],
        )?;
    }
    Ok(())
}

/// Upsert satu record tanpa menyentuh bookmark pengguna.
pub fn upsert_record(conn: &Connection, record: &RamaRecord, now_ms: i64) -> Result<bool, DbError> {
    let existing: Option<(String, bool)> = conn
        .query_row(
            "SELECT datestamp_utc, is_bookmarked FROM rama_records WHERE oai_identifier = ?1",
            rusqlite::params![record.oai_identifier],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, bool>(1)?)),
        )
        .optional()?;
    if let Some((stored_datestamp, _)) = &existing
        && !datestamp_not_older(&record.datestamp_utc, stored_datestamp)
    {
        return Ok(false);
    }

    let authors_json = serde_json::to_string(&record.authors)?;
    let advisors_json = serde_json::to_string(&record.advisors)?;
    let subjects_json = serde_json::to_string(&record.subjects)?;
    let set_specs_json = serde_json::to_string(&record.set_specs)?;
    let has_full_text = record.tier == AttachmentTier::FullPdf;

    conn.execute(
        "INSERT INTO rama_records (
            oai_identifier, eprint_id, datestamp_utc, is_deleted, status_code, record_type,
            qualification_level, qualification_name, prodi_code, prodi_name, title_raw, title_clean,
            title_is_ocr_noisy, abstract_raw, abstract_clean, authors_json, advisors_json,
            subjects_json, set_specs_json, date_raw, issued_raw, pub_year, eprint_url,
            has_full_text, attachment_tier, metadata_source, harvested_at_ms
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17,
                   ?18, ?19, ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27)
         ON CONFLICT(oai_identifier) DO UPDATE SET
            eprint_id           = excluded.eprint_id,
            datestamp_utc       = excluded.datestamp_utc,
            is_deleted          = excluded.is_deleted,
            status_code         = excluded.status_code,
            record_type         = excluded.record_type,
            qualification_level = excluded.qualification_level,
            qualification_name  = excluded.qualification_name,
            prodi_code          = excluded.prodi_code,
            prodi_name          = excluded.prodi_name,
            title_raw           = excluded.title_raw,
            title_clean         = excluded.title_clean,
            title_is_ocr_noisy  = excluded.title_is_ocr_noisy,
            abstract_raw        = excluded.abstract_raw,
            abstract_clean      = excluded.abstract_clean,
            authors_json        = excluded.authors_json,
            advisors_json       = excluded.advisors_json,
            subjects_json       = excluded.subjects_json,
            set_specs_json      = excluded.set_specs_json,
            date_raw            = excluded.date_raw,
            issued_raw          = excluded.issued_raw,
            pub_year            = excluded.pub_year,
            eprint_url          = excluded.eprint_url,
            has_full_text       = excluded.has_full_text,
            attachment_tier     = excluded.attachment_tier,
            metadata_source     = excluded.metadata_source,
            harvested_at_ms     = excluded.harvested_at_ms",
        rusqlite::params![
            record.oai_identifier,
            record.eprint_id,
            record.datestamp_utc,
            record.is_deleted,
            record.status.as_db(),
            record.record_type,
            record.qualification_level.map(|level| level.as_db()),
            record.qualification_name,
            record.prodi_code,
            record.prodi_name,
            record.title_raw,
            record.title_clean,
            record.title_is_ocr_noisy,
            record.abstract_raw,
            record.abstract_clean,
            authors_json,
            advisors_json,
            subjects_json,
            set_specs_json,
            record.date_raw,
            record.issued_raw,
            record.pub_year,
            record.eprint_url,
            has_full_text,
            record.tier.as_db(),
            record.source.as_db(),
            now_ms,
        ],
    )?;
    Ok(true)
}

/// Menyinkronkan lampiran satu record: upsert baru, hapus yang hilang.
///
/// Mengembalikan jalur lokal berkas yang harus dihapus pemanggil.
pub fn sync_attachments(
    conn: &Connection,
    record: &RamaRecord,
    now_ms: i64,
) -> Result<Vec<String>, DbError> {
    let mut removed_files: Vec<String> = Vec::new();
    for attachment in &record.attachments {
        conn.execute(
            "INSERT INTO rama_attachments (oai_identifier, doc_slot, url, file_name, extension,
                                           category, access_rights)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(oai_identifier, url) DO UPDATE SET
                doc_slot      = excluded.doc_slot,
                file_name     = excluded.file_name,
                extension     = excluded.extension,
                category      = excluded.category,
                access_rights = excluded.access_rights",
            rusqlite::params![
                record.oai_identifier,
                attachment.doc_slot,
                attachment.url,
                attachment.file_name,
                attachment.extension,
                attachment.category.as_db(),
                attachment.access_rights.as_db(),
            ],
        )?;
    }

    let existing: Vec<(i64, String, Option<String>, String)> = {
        let mut stmt = conn.prepare(
            "SELECT id, url, local_path, category FROM rama_attachments WHERE oai_identifier = ?1",
        )?;
        let rows = stmt.query_map(rusqlite::params![record.oai_identifier], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, String>(3)?,
            ))
        })?;
        rows.collect::<rusqlite::Result<Vec<_>>>()?
    };

    for (id, url, local_path, _category) in existing {
        let still_present = record.attachments.iter().any(|att| att.url == url);
        if still_present {
            continue;
        }
        if record.is_bookmarked {
            conn.execute(
                "UPDATE rama_attachments SET access_rights = 'unknown' WHERE id = ?1",
                rusqlite::params![id],
            )?;
            continue;
        }
        conn.execute(
            "DELETE FROM rama_attachments WHERE id = ?1",
            rusqlite::params![id],
        )?;
        if let Some(path) = local_path {
            removed_files.push(path);
        }
    }

    let _ = now_ms;
    Ok(removed_files)
}

/// Menandai record terhapus: tombstone dipertahankan, FTS & lampiran dibersihkan.
pub fn mark_deleted(conn: &Connection, oai_identifier: &str) -> Result<Vec<String>, DbError> {
    let local_paths: Vec<String> = {
        let mut stmt = conn.prepare(
            "SELECT local_path FROM rama_attachments
             WHERE oai_identifier = ?1 AND local_path IS NOT NULL",
        )?;
        let rows = stmt.query_map(rusqlite::params![oai_identifier], |row| {
            row.get::<_, String>(0)
        })?;
        rows.collect::<rusqlite::Result<Vec<_>>>()?
    };
    conn.execute(
        "DELETE FROM rama_attachments WHERE oai_identifier = ?1",
        rusqlite::params![oai_identifier],
    )?;
    conn.execute(
        "UPDATE rama_records SET is_deleted = 1, has_full_text = 0, attachment_tier = 'metadata_only'
         WHERE oai_identifier = ?1",
        rusqlite::params![oai_identifier],
    )?;
    remove_from_fts(conn, oai_identifier)?;
    Ok(local_paths)
}

/// Menulis satu halaman OAI dalam satu transaksi `IMMEDIATE` (urutan §6.4).
pub fn apply_harvest_page(
    conn: &mut Connection,
    records: &[RamaRecord],
    now_ms: i64,
) -> Result<PageWriteOutcome, DbError> {
    let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    let mut outcome = PageWriteOutcome::default();

    {
        let mut seen: Vec<String> = Vec::new();
        for record in records {
            if let (Some(code), Some(name)) = (&record.prodi_code, &record.prodi_name) {
                if seen.contains(code) {
                    continue;
                }
                seen.push(code.clone());
                upsert_department(
                    &tx,
                    &Department {
                        code: code.clone(),
                        display_name: name.clone(),
                        raw_value: name.clone(),
                        record_count: 0,
                    },
                )?;
            }
        }
    }

    for record in records {
        if record.is_deleted {
            // Tombstone: identifier yang belum dikenal tetap disimpan, tetapi
            // metadata record yang sudah ada TIDAK ditimpa dengan nilai kosong.
            let exists: Option<i64> = tx
                .query_row(
                    "SELECT 1 FROM rama_records WHERE oai_identifier = ?1",
                    rusqlite::params![record.oai_identifier],
                    |row| row.get(0),
                )
                .optional()?;
            if exists.is_none() {
                upsert_record(&tx, record, now_ms)?;
            }
            outcome.deleted_upserted += 1;
            let removed = mark_deleted(&tx, &record.oai_identifier)?;
            outcome.attachments_removed.extend(removed);
            continue;
        }
        let stored = upsert_record(&tx, record, now_ms)?;
        if !stored {
            continue;
        }
        outcome.records_upserted += 1;
        let removed = sync_attachments(&tx, record, now_ms)?;
        outcome.attachments_removed.extend(removed);
        index_record_fts(&tx, record)?;
    }

    refresh_department_counts(&tx)?;
    tx.commit()?;
    Ok(outcome)
}

fn row_to_record(row: &rusqlite::Row<'_>) -> rusqlite::Result<RamaRecord> {
    let authors_json: String = row.get("authors_json")?;
    let advisors_json: String = row.get("advisors_json")?;
    let subjects_json: String = row.get("subjects_json")?;
    let set_specs_json: String = row.get("set_specs_json")?;
    let qualification_level: Option<String> = row.get("qualification_level")?;

    Ok(RamaRecord {
        oai_identifier: row.get("oai_identifier")?,
        eprint_id: row.get("eprint_id")?,
        datestamp_utc: row.get("datestamp_utc")?,
        is_deleted: row.get::<_, i64>("is_deleted")? == 1,
        status: StatusCode::from_db(&row.get::<_, String>("status_code")?),
        record_type: row.get("record_type")?,
        qualification_level: qualification_level
            .as_deref()
            .and_then(unimal_model::QualificationLevel::parse),
        qualification_name: row.get("qualification_name")?,
        prodi_code: row.get("prodi_code")?,
        prodi_name: row.get("prodi_name")?,
        title_raw: row.get("title_raw")?,
        title_clean: row.get("title_clean")?,
        title_is_ocr_noisy: row.get::<_, i64>("title_is_ocr_noisy")? == 1,
        abstract_raw: row.get("abstract_raw")?,
        abstract_clean: row.get("abstract_clean")?,
        authors: serde_json::from_str::<Vec<PersonName>>(&authors_json).unwrap_or_default(),
        advisors: serde_json::from_str::<Vec<PersonName>>(&advisors_json).unwrap_or_default(),
        subjects: serde_json::from_str::<Vec<Subject>>(&subjects_json).unwrap_or_default(),
        set_specs: serde_json::from_str::<Vec<String>>(&set_specs_json).unwrap_or_default(),
        date_raw: row.get("date_raw")?,
        issued_raw: row.get("issued_raw")?,
        pub_year: row.get("pub_year")?,
        eprint_url: row.get("eprint_url")?,
        attachments: Vec::new(),
        tier: AttachmentTier::from_db(&row.get::<_, String>("attachment_tier")?),
        source: MetadataSource::from_db(&row.get::<_, String>("metadata_source")?),
        is_bookmarked: row.get::<_, i64>("is_bookmarked")? == 1,
    })
}

fn load_attachments(
    conn: &Connection,
    oai_identifier: &str,
) -> Result<Vec<RamaAttachment>, DbError> {
    let mut stmt = conn.prepare(
        "SELECT id, doc_slot, url, file_name, extension, category, access_rights,
                local_path, local_size_bytes
         FROM rama_attachments WHERE oai_identifier = ?1 ORDER BY id",
    )?;
    let rows = stmt.query_map(rusqlite::params![oai_identifier], |row| {
        Ok(RamaAttachment {
            id: Some(row.get(0)?),
            doc_slot: row.get::<_, Option<i64>>(1)?.map(|slot| slot as u32),
            url: row.get(2)?,
            file_name: row.get(3)?,
            extension: row.get(4)?,
            category: AttachmentCategory::from_db(&row.get::<_, String>(5)?),
            access_rights: AccessRights::from_db(&row.get::<_, String>(6)?),
            local_path: row.get(7)?,
            local_size_bytes: row.get::<_, Option<i64>>(8)?.map(|size| size as u64),
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

/// Detail satu record beserta lampirannya.
pub fn get_record(conn: &Connection, oai_identifier: &str) -> Result<RamaRecord, DbError> {
    let mut record = conn
        .query_row(
            "SELECT * FROM rama_records WHERE oai_identifier = ?1",
            rusqlite::params![oai_identifier],
            row_to_record,
        )
        .optional()?
        .ok_or_else(|| DbError::NotFound(oai_identifier.to_owned()))?;
    record.attachments = load_attachments(conn, oai_identifier)?;
    Ok(record)
}

/// Daftar record ringan (tanpa lampiran) untuk agregasi dosen.
pub fn light_records(conn: &Connection, published_only: bool) -> Result<Vec<RamaRecord>, DbError> {
    let mut stmt = conn.prepare(
        "SELECT * FROM rama_records WHERE is_deleted = 0 AND (?1 = 0 OR status_code = 'pub')",
    )?;
    let rows = stmt.query_map(rusqlite::params![i64::from(published_only)], row_to_record)?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

/// Record berdasarkan daftar identifier (dipakai ekspor).
pub fn records_by_ids(conn: &Connection, ids: &[String]) -> Result<Vec<RamaRecord>, DbError> {
    let mut out = Vec::new();
    for id in ids {
        let record = conn
            .query_row(
                "SELECT * FROM rama_records WHERE oai_identifier = ?1 AND is_deleted = 0",
                rusqlite::params![id],
                row_to_record,
            )
            .optional()?;
        if let Some(mut record) = record {
            record.authors = record
                .authors
                .into_iter()
                .map(|person| PersonName {
                    raw: unimal_model_redacted(&person.raw),
                    display: person.display,
                })
                .collect();
            out.push(record);
        }
    }
    Ok(out)
}

/// Sensor pertahanan-berlapis untuk `raw` yang mungkin memuat NIM.
fn unimal_model_redacted(raw: &str) -> String {
    let digits = raw
        .chars()
        .filter(|c| c.is_ascii_digit())
        .collect::<String>();
    if (9..=12).contains(&digits.len()) {
        String::new()
    } else {
        raw.to_owned()
    }
}

/// Mencari record; `query` kosong berarti daftar terbaru sesuai filter.
pub fn search(
    conn: &Connection,
    query: &str,
    filters: &SearchFilters,
    page: Page,
    published_default: bool,
) -> Result<SearchPage, DbError> {
    let page = page.clamped();
    let status = filters
        .status
        .map(|value| value.as_db().to_owned())
        .or_else(|| published_default.then(|| "pub".to_owned()));
    let prodi = filters.prodi_code.clone();
    let qual = filters
        .qualification_level
        .map(|level| level.as_db().to_owned());
    let year_from = filters.year_from;
    let year_to = filters.year_to;
    let full_text_only = i64::from(filters.full_text_only);
    // Filter set memakai kutip penutup sebagai batas elemen JSON, sehingga `status=pub`
    // tidak ikut cocok dengan `status=unpublished`.
    let set_spec = filters.set_spec.clone().filter(|value| !value.is_empty());
    // Subjek disaring lewat `json_each` agar hanya field `code` yang cocok (bukan label).
    let subject_code = filters
        .subject_code
        .clone()
        .filter(|value| !value.is_empty());
    // Nama pembimbing dicocokkan tanpa beda huruf besar/kecil; JSON menyimpan `raw` dan `display`.
    let advisor_name = filters
        .advisor_name
        .clone()
        .filter(|value| !value.trim().is_empty())
        .map(|value| value.trim().to_lowercase());

    let fts = crate::fts::build_fts_query(query);
    let status_param = status.clone();
    let prodi_param = prodi.clone();
    let qual_param = qual.clone();

    if let Some(match_query) = fts {
        let total: i64 = conn.query_row(
            "SELECT COUNT(*) FROM rama_fts
             JOIN rama_records r ON r.oai_identifier = rama_fts.oai_identifier
             WHERE rama_fts MATCH ?1 AND r.is_deleted = 0
               AND (?2 IS NULL OR r.status_code = ?2)
               AND (?3 IS NULL OR r.prodi_code = ?3)
               AND (?4 IS NULL OR r.qualification_level = ?4)
               AND (?5 IS NULL OR r.pub_year >= ?5)
               AND (?6 IS NULL OR r.pub_year <= ?6)
               AND (?7 = 0 OR r.has_full_text = 1)
               AND (?8 IS NULL OR instr(r.set_specs_json, char(34) || ?8 || char(34)) > 0)
               AND (?9 IS NULL OR EXISTS (
                     SELECT 1 FROM json_each(r.subjects_json) j
                     WHERE json_extract(j.value, '$.code') = ?9))
               AND (?10 IS NULL OR instr(lower(r.advisors_json), ?10) > 0)",
            rusqlite::params![
                match_query,
                status_param,
                prodi_param,
                qual_param,
                year_from,
                year_to,
                full_text_only,
                set_spec.clone(),
                subject_code.clone(),
                advisor_name.clone()
            ],
            |row| row.get(0),
        )?;
        let mut stmt = conn.prepare(
            "SELECT r.oai_identifier, r.title_clean, r.pub_year, r.prodi_name,
                    snippet(rama_fts, 2, char(2), char(3), '…', 20) AS snip,
                    bm25(rama_fts, 0.0, 8.0, 2.0, 4.0, 4.0, 1.5, 1.5) AS score
             FROM rama_fts
             JOIN rama_records r ON r.oai_identifier = rama_fts.oai_identifier
             WHERE rama_fts MATCH ?1 AND r.is_deleted = 0
               AND (?2 IS NULL OR r.status_code = ?2)
               AND (?3 IS NULL OR r.prodi_code = ?3)
               AND (?4 IS NULL OR r.qualification_level = ?4)
               AND (?5 IS NULL OR r.pub_year >= ?5)
               AND (?6 IS NULL OR r.pub_year <= ?6)
               AND (?7 = 0 OR r.has_full_text = 1)
               AND (?8 IS NULL OR instr(r.set_specs_json, char(34) || ?8 || char(34)) > 0)
               AND (?9 IS NULL OR EXISTS (
                     SELECT 1 FROM json_each(r.subjects_json) j
                     WHERE json_extract(j.value, '$.code') = ?9))
               AND (?10 IS NULL OR instr(lower(r.advisors_json), ?10) > 0)
             ORDER BY score, r.pub_year DESC, r.oai_identifier
             LIMIT ?11 OFFSET ?12",
        )?;
        let rows = stmt.query_map(
            rusqlite::params![
                match_query,
                status_param,
                prodi_param,
                qual_param,
                year_from,
                year_to,
                full_text_only,
                set_spec,
                subject_code,
                advisor_name,
                page.limit,
                page.offset
            ],
            |row| {
                Ok(SearchHit {
                    oai_identifier: row.get(0)?,
                    title_clean: row.get(1)?,
                    pub_year: row.get(2)?,
                    prodi_name: row.get(3)?,
                    snippet: row.get(4)?,
                    score: row.get::<_, Option<f64>>(5)?.unwrap_or(0.0),
                })
            },
        )?;
        let items = rows.collect::<rusqlite::Result<Vec<_>>>()?;
        let has_more = i64::from(page.offset) + (items.len() as i64) < total;
        return Ok(SearchPage {
            items,
            total: total as u64,
            has_more,
        });
    }

    let total: i64 = conn.query_row(
        "SELECT COUNT(*) FROM rama_records r
         WHERE r.is_deleted = 0
           AND (?1 IS NULL OR r.status_code = ?1)
           AND (?2 IS NULL OR r.prodi_code = ?2)
           AND (?3 IS NULL OR r.qualification_level = ?3)
           AND (?4 IS NULL OR r.pub_year >= ?4)
           AND (?5 IS NULL OR r.pub_year <= ?5)
           AND (?6 = 0 OR r.has_full_text = 1)
           AND (?7 IS NULL OR instr(r.set_specs_json, char(34) || ?7 || char(34)) > 0)
           AND (?8 IS NULL OR EXISTS (
                 SELECT 1 FROM json_each(r.subjects_json) j
                 WHERE json_extract(j.value, '$.code') = ?8))
           AND (?9 IS NULL OR instr(lower(r.advisors_json), ?9) > 0)",
        rusqlite::params![
            status,
            prodi,
            qual,
            year_from,
            year_to,
            full_text_only,
            set_spec.clone(),
            subject_code.clone(),
            advisor_name.clone()
        ],
        |row| row.get(0),
    )?;
    let mut stmt = conn.prepare(
        "SELECT r.oai_identifier, r.title_clean, r.pub_year, r.prodi_name
         FROM rama_records r
         WHERE r.is_deleted = 0
           AND (?1 IS NULL OR r.status_code = ?1)
           AND (?2 IS NULL OR r.prodi_code = ?2)
           AND (?3 IS NULL OR r.qualification_level = ?3)
           AND (?4 IS NULL OR r.pub_year >= ?4)
           AND (?5 IS NULL OR r.pub_year <= ?5)
           AND (?6 = 0 OR r.has_full_text = 1)
           AND (?7 IS NULL OR instr(r.set_specs_json, char(34) || ?7 || char(34)) > 0)
           AND (?8 IS NULL OR EXISTS (
                 SELECT 1 FROM json_each(r.subjects_json) j
                 WHERE json_extract(j.value, '$.code') = ?8))
           AND (?9 IS NULL OR instr(lower(r.advisors_json), ?9) > 0)
         ORDER BY r.pub_year DESC, r.harvested_at_ms DESC, r.oai_identifier
         LIMIT ?10 OFFSET ?11",
    )?;
    let rows = stmt.query_map(
        rusqlite::params![
            status_param,
            prodi_param,
            qual_param,
            year_from,
            year_to,
            full_text_only,
            set_spec,
            subject_code,
            advisor_name,
            page.limit,
            page.offset
        ],
        |row| {
            Ok(SearchHit {
                oai_identifier: row.get(0)?,
                title_clean: row.get(1)?,
                pub_year: row.get(2)?,
                prodi_name: row.get(3)?,
                snippet: None,
                score: 0.0,
            })
        },
    )?;
    let items = rows.collect::<rusqlite::Result<Vec<_>>>()?;
    let has_more = i64::from(page.offset) + (items.len() as i64) < total;
    Ok(SearchPage {
        items,
        total: total as u64,
        has_more,
    })
}

/// Membalik status bookmark secara atomik, mengembalikan status baru.
pub fn toggle_bookmark(
    conn: &Connection,
    oai_identifier: &str,
    now_ms: i64,
) -> Result<bool, DbError> {
    let current: Option<bool> = conn
        .query_row(
            "SELECT is_bookmarked FROM rama_records WHERE oai_identifier = ?1",
            rusqlite::params![oai_identifier],
            |row| row.get(0),
        )
        .optional()?;
    let current = current.ok_or_else(|| DbError::NotFound(oai_identifier.to_owned()))?;
    let next = !current;
    conn.execute(
        "UPDATE rama_records SET is_bookmarked = ?2,
            bookmarked_at_ms = CASE WHEN ?2 = 1 THEN ?3 ELSE NULL END
         WHERE oai_identifier = ?1",
        rusqlite::params![oai_identifier, next, now_ms],
    )?;
    Ok(next)
}

/// Daftar bookmark terbaru.
pub fn list_bookmarks(conn: &Connection, page: Page) -> Result<Vec<RamaRecord>, DbError> {
    let page = page.clamped();
    let mut stmt = conn.prepare(
        "SELECT * FROM rama_records WHERE is_bookmarked = 1 AND is_deleted = 0
         ORDER BY bookmarked_at_ms DESC LIMIT ?1 OFFSET ?2",
    )?;
    let rows = stmt.query_map(rusqlite::params![page.limit, page.offset], row_to_record)?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

/// Katalog prodi.
pub fn list_departments(conn: &Connection) -> Result<Vec<Department>, DbError> {
    let mut stmt = conn.prepare(
        "SELECT code, display_name, raw_value, record_count FROM rama_departments
         ORDER BY display_name",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(Department {
            code: row.get(0)?,
            display_name: row.get(1)?,
            raw_value: row.get(2)?,
            record_count: row.get::<_, i64>(3)? as u32,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

/// Daftar subjek unik yang tersimpan.
pub fn list_subjects(conn: &Connection) -> Result<Vec<Subject>, DbError> {
    let records = light_records(conn, false)?;
    let mut out: Vec<Subject> = Vec::new();
    for record in records {
        for subject in record.subjects {
            if !out.iter().any(|existing| existing.code == subject.code) {
                out.push(subject);
            }
        }
    }
    out.sort_by(|a, b| a.label.cmp(&b.label));
    Ok(out)
}

/// Daftar set RAMA hasil `sync_rama_sets` (dipakai UI untuk chip filter status/jenis/subjek).
///
/// Urut `set_kind` lalu `set_name` agar tampilan stabil. Mengembalikan `Vec` kosong bila belum
/// pernah disinkronkan — bukan galat, karena set bersifat pelengkap.
pub fn list_rama_sets(conn: &Connection) -> Result<Vec<RamaSet>, DbError> {
    let mut stmt = conn.prepare(
        "SELECT set_spec_raw, set_spec_decoded, set_kind, set_name FROM rama_sets
         ORDER BY set_kind, set_name, set_spec_raw",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(RamaSet {
            set_spec_raw: row.get(0)?,
            set_spec_decoded: row.get(1)?,
            set_kind: row.get(2)?,
            set_name: row.get(3)?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
}

/// Membangun ulang indeks FTS dari tabel `rama_records` (perbaikan setelah drift/korupsi).
///
/// Dipakai bila `self_check` melaporkan `fts_index_consistency` gagal (tulisan terpotong saat
/// aplikasi mati di tengah halaman). Aman dijalankan berulang: indeks dikosongkan lalu diisi ulang
/// dari record hidup. Mengembalikan jumlah record yang terindeks ulang.
pub fn reindex_fts(conn: &mut Connection) -> Result<u64, DbError> {
    let tx = conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
    tx.execute("DELETE FROM rama_fts", [])?;
    tx.execute("DELETE FROM rama_fts_map", [])?;
    let mut count = 0_u64;
    {
        let mut stmt =
            tx.prepare("SELECT * FROM rama_records WHERE is_deleted = 0 ORDER BY oai_identifier")?;
        let rows = stmt.query_map([], row_to_record)?;
        for record in rows {
            let record = record?;
            index_record_fts(&tx, &record)?;
            count += 1;
        }
    }
    tx.commit()?;
    Ok(count)
}

/// Statistik katalog: seluruh angka dihitung ulang dari tabel (tidak pernah basi).
pub fn statistics(conn: &Connection) -> Result<RamaStatistics, DbError> {
    let count = |sql: &str| -> Result<u64, DbError> {
        let value: i64 = conn.query_row(sql, [], |row| row.get(0))?;
        Ok(value as u64)
    };
    let records_live = count("SELECT COUNT(*) FROM rama_records WHERE is_deleted = 0")?;
    let records_tombstoned = count("SELECT COUNT(*) FROM rama_records WHERE is_deleted = 1")?;
    let bookmarks =
        count("SELECT COUNT(*) FROM rama_records WHERE is_bookmarked = 1 AND is_deleted = 0")?;
    let attachments_total = count(
        "SELECT COUNT(*) FROM rama_attachments a
         JOIN rama_records r ON r.oai_identifier = a.oai_identifier AND r.is_deleted = 0",
    )?;
    let attachments_with_slot = count(
        "SELECT COUNT(*) FROM rama_attachments a
         JOIN rama_records r ON r.oai_identifier = a.oai_identifier AND r.is_deleted = 0
         WHERE a.doc_slot IS NOT NULL",
    )?;
    let attachments_downloaded =
        count("SELECT COUNT(*) FROM rama_attachments WHERE local_path IS NOT NULL")?;
    let attachments_bytes: i64 = conn.query_row(
        "SELECT COALESCE(SUM(local_size_bytes), 0) FROM rama_attachments
         WHERE local_path IS NOT NULL",
        [],
        |row| row.get(0),
    )?;
    let departments = count("SELECT COUNT(*) FROM rama_departments")?;
    let subjects = count(
        "SELECT COUNT(DISTINCT json_extract(j.value, '$.code'))
         FROM rama_records r, json_each(r.subjects_json) j
         WHERE r.is_deleted = 0 AND json_extract(j.value, '$.code') IS NOT NULL",
    )?;
    let page_count: i64 = conn.query_row("PRAGMA page_count", [], |row| row.get(0))?;
    let page_size: i64 = conn.query_row("PRAGMA page_size", [], |row| row.get(0))?;
    let state = crate::sync_state::load(conn)?;
    Ok(RamaStatistics {
        records_live,
        records_tombstoned,
        bookmarks,
        attachments_total,
        attachments_with_slot,
        attachments_downloaded,
        attachments_bytes: attachments_bytes as u64,
        departments,
        subjects,
        database_bytes: (page_count * page_size).max(0) as u64,
        pages_fetched_session: state.pages_fetched_session,
        records_total_indexed: state.records_total_indexed,
        last_sync_at_ms: state.last_sync_at_ms,
    })
}

/// Jumlah record yang saat ini terindeks.
pub fn count_records(conn: &Connection) -> Result<u64, DbError> {
    let count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM rama_records WHERE is_deleted = 0",
        [],
        |row| row.get(0),
    )?;
    Ok(count as u64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Database;

    fn sample_record() -> RamaRecord {
        let mut record = RamaRecord::tombstone("oai::3", "2025-05-05T05:05:05Z");
        record.is_deleted = false;
        record.title_raw = "Judul Contoh Energi".to_owned();
        record.title_clean = "Judul Contoh Energi".to_owned();
        record.prodi_code = Some("21101".to_owned());
        record.prodi_name = Some("S2 Teknik Energi Terbarukan".to_owned());
        record.status = StatusCode::Published;
        record.pub_year = Some(2025);
        record.authors = vec![PersonName {
            raw: "Contoh, Mahasiswa".to_owned(),
            display: "Mahasiswa Contoh".to_owned(),
        }];
        record
    }

    fn write(db: &Database, records: &[RamaRecord]) {
        db.with_conn(|conn| apply_harvest_page(conn, records, 1_000))
            .expect("tulis halaman");
    }

    #[test]
    fn db03_upsert_keeps_bookmark() {
        let db = Database::open_in_memory().expect("db");
        write(&db, &[sample_record()]);
        let marked = db
            .with_conn(|conn| toggle_bookmark(conn, "oai::3", 42))
            .expect("bookmark");
        assert!(marked);
        let mut updated = sample_record();
        updated.title_clean = "Judul Contoh Energi Baru".to_owned();
        updated.datestamp_utc = "2025-06-06T06:06:06Z".to_owned();
        write(&db, &[updated]);
        let record = db
            .with_conn(|conn| get_record(conn, "oai::3"))
            .expect("detail");
        assert!(record.is_bookmarked);
        assert_eq!(record.title_clean, "Judul Contoh Energi Baru");
    }

    #[test]
    fn older_datestamp_is_ignored() {
        let db = Database::open_in_memory().expect("db");
        write(&db, &[sample_record()]);
        let mut older = sample_record();
        older.title_clean = "Judul Lama".to_owned();
        older.datestamp_utc = "2020-01-01T00:00:00Z".to_owned();
        write(&db, &[older]);
        let record = db
            .with_conn(|conn| get_record(conn, "oai::3"))
            .expect("detail");
        assert_eq!(record.title_clean, "Judul Contoh Energi");
    }

    #[test]
    fn deleted_record_is_tombstoned_and_removed_from_fts() {
        let db = Database::open_in_memory().expect("db");
        write(&db, &[sample_record()]);
        let mut tombstone = RamaRecord::tombstone("oai::3", "2025-07-07T07:07:07Z");
        tombstone.datestamp_utc = "2025-07-07T07:07:07Z".to_owned();
        write(&db, &[tombstone]);
        let page = db
            .with_conn(|conn| {
                search(
                    conn,
                    "Energi",
                    &SearchFilters::default(),
                    Page::default(),
                    false,
                )
            })
            .expect("cari");
        assert!(page.items.is_empty(), "record terhapus tidak boleh muncul");
        let record = db
            .with_conn(|conn| get_record(conn, "oai::3"))
            .expect("tombstone tetap ada");
        assert!(record.is_deleted);
    }

    /// Semantik yang terverifikasi pada sinkron live RAMA (lihat docs/rama-live-check.md):
    /// halaman berisi record hidup + tombstone; tombstone tetap tersimpan sebagai baris
    /// tetapi tidak dihitung sebagai record terindeks.
    #[test]
    fn page_mixture_counts_only_live_records() {
        let db = Database::open_in_memory().expect("db");
        let mut page: Vec<RamaRecord> = (0..5)
            .map(|index| {
                let mut record = sample_record();
                record.oai_identifier = format!("oai::live{index}");
                record
            })
            .collect();
        for index in 0..2 {
            let mut tombstone =
                RamaRecord::tombstone(&format!("oai::gone{index}"), "2025-08-08T08:08:08Z");
            tombstone.datestamp_utc = "2025-08-08T08:08:08Z".to_owned();
            page.push(tombstone);
        }
        let outcome = db
            .with_conn(|conn| {
                let outcome = apply_harvest_page(conn, &page, 2_000)?;
                crate::sync_state::bump_page_counters(
                    conn,
                    u64::from(outcome.records_upserted),
                    2_000,
                )?;
                Ok(outcome)
            })
            .expect("tulis halaman campuran");
        assert_eq!(outcome.records_upserted, 5);
        assert_eq!(outcome.deleted_upserted, 2);
        let rows: i64 = db
            .with_conn(|conn| {
                conn.query_row("SELECT COUNT(*) FROM rama_records", [], |row| row.get(0))
                    .map_err(DbError::from)
            })
            .expect("hitung baris");
        assert_eq!(rows, 7, "tombstone tetap punya baris");
        let live = db
            .with_conn(|conn| count_records(conn))
            .expect("hitung hidup");
        assert_eq!(live, 5);
        let state = db
            .with_conn(|conn| crate::sync_state::load(conn))
            .expect("state");
        assert_eq!(state.records_total_indexed, 5);
        assert_eq!(state.pages_fetched_session, 1);
    }

    /// `statistics` harus melaporkan angka nyata: tombstone tidak dihitung sebagai record
    /// hidup, lampiran tombstone tidak dihitung, dan subjek dihitung unik per kode.
    #[test]
    fn statistics_report_real_counts_not_cumulative() {
        let db = Database::open_in_memory().expect("db");
        let mut first = sample_record();
        first.subjects = vec![
            Subject {
                code: "S1".to_owned(),
                label: "Teknik".to_owned(),
            },
            Subject {
                code: "S2".to_owned(),
                label: "Energi".to_owned(),
            },
        ];
        first.attachments = vec![
            RamaAttachment {
                id: None,
                doc_slot: Some(1),
                url: "https://rama.unimal.ac.id/id/eprint/3/1/cover.pdf".to_owned(),
                file_name: "cover.pdf".to_owned(),
                extension: "pdf".to_owned(),
                category: AttachmentCategory::Cover,
                access_rights: AccessRights::Public,
                local_path: None,
                local_size_bytes: None,
            },
            RamaAttachment {
                id: None,
                doc_slot: None,
                url: "https://rama.unimal.ac.id/id/eprint/3/2/lampiran.pdf".to_owned(),
                file_name: "lampiran.pdf".to_owned(),
                extension: "pdf".to_owned(),
                category: AttachmentCategory::Other,
                access_rights: AccessRights::Public,
                local_path: None,
                local_size_bytes: None,
            },
        ];
        let mut second = sample_record();
        second.oai_identifier = "oai::4".to_owned();
        second.subjects = vec![Subject {
            code: "S1".to_owned(),
            label: "Teknik".to_owned(),
        }];
        write(&db, &[first.clone(), second]);
        db.with_conn(|conn| {
            crate::sync_state::bump_page_counters(conn, 2, 2_000)?;
            toggle_bookmark(conn, "oai::4", 5)
        })
        .expect("bookmark + penghitung");

        let before = db
            .with_conn(|conn| statistics(conn))
            .expect("statistik awal");
        assert_eq!(before.records_live, 2);
        assert_eq!(before.records_tombstoned, 0);
        assert_eq!(before.bookmarks, 1);
        assert_eq!(before.attachments_total, 2);
        assert_eq!(before.attachments_with_slot, 1);
        assert_eq!(before.attachments_downloaded, 0);
        assert_eq!(before.subjects, 2, "S1 dan S2 unik");
        assert!(before.database_bytes > 0);

        // Tombstone: baris hidup turun, lampirannya tidak lagi dihitung sebagai milik record hidup.
        let mut tombstone = RamaRecord::tombstone("oai::3", "2026-01-01T00:00:00Z");
        tombstone.datestamp_utc = "2026-01-01T00:00:00Z".to_owned();
        write(&db, &[tombstone]);
        let after = db
            .with_conn(|conn| statistics(conn))
            .expect("statistik akhir");
        assert_eq!(after.records_live, 1);
        assert_eq!(after.records_tombstoned, 1);
        assert_eq!(after.attachments_total, 0);
        assert_eq!(after.attachments_with_slot, 0);
        assert_eq!(after.bookmarks, 1, "bookmark pada record lain tetap");
        assert_eq!(
            after.records_total_indexed, 2,
            "penghitung kumulatif tidak berkurang saat ada tombstone"
        );
        assert!(
            after.records_total_indexed > after.records_live,
            "inilah alasan UI wajib memakai statistics(), bukan penghitung kumulatif"
        );
    }

    /// Skenario perangkat: UI mencari/membaca statistik sementara harvester menulis halaman.
    /// Semua operasi harus lulus tanpa galat "database teracuni"/busy, dan angka akhir konsisten.
    /// Pembaca diberi jeda 2 ms agar tes tidak menghabiskan CPU runner (bound ~1-3 s).
    #[test]
    fn concurrent_reads_during_writes_stay_consistent() {
        use std::sync::Arc;
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::time::Duration;

        let db = Arc::new(Database::open_in_memory().expect("db"));
        let stop = Arc::new(AtomicBool::new(false));

        let readers: Vec<_> = (0..2)
            .map(|_| {
                let db = Arc::clone(&db);
                let stop = Arc::clone(&stop);
                std::thread::spawn(move || {
                    let mut queries = 0_u32;
                    while !stop.load(Ordering::Relaxed) {
                        db.with_conn(|conn| {
                            search(
                                conn,
                                "energi",
                                &SearchFilters::default(),
                                Page::default(),
                                false,
                            )?;
                            count_records(conn)?;
                            statistics(conn)?;
                            Ok(())
                        })
                        .expect("baca saat menulis tidak boleh gagal");
                        queries += 1;
                        std::thread::sleep(Duration::from_millis(2));
                    }
                    queries
                })
            })
            .collect();

        for page in 0..10_u32 {
            let records: Vec<RamaRecord> = (0..100)
                .map(|item| {
                    let mut record = sample_record();
                    record.oai_identifier = format!("oai::c{page}-{item}");
                    record.title_clean = format!("Judul Contoh Energi {page}-{item}");
                    record
                })
                .collect();
            write(&db, &records);
        }
        stop.store(true, Ordering::Relaxed);

        let mut total_queries = 0_u32;
        for reader in readers {
            total_queries += reader.join().expect("thread pembaca");
        }
        assert!(total_queries > 0, "pembaca sempat berjalan");

        let stats = db.with_conn(|conn| statistics(conn)).expect("statistik");
        assert_eq!(stats.records_live, 1_000, "10 halaman x 100 record");
        assert_eq!(stats.records_tombstoned, 0);
        let hits = db
            .with_conn(|conn| {
                search(
                    conn,
                    "energi",
                    &SearchFilters::default(),
                    Page::default(),
                    false,
                )
            })
            .expect("cari akhir");
        assert_eq!(hits.total, 1_000, "FTS lengkap setelah penulisan selesai");
    }

    /// `reindex_fts` harus memulihkan indeks yang drift (mis. setelah tulisan terpotong).
    #[test]
    fn reindex_repairs_drifted_fts() {
        let db = Database::open_in_memory().expect("db");
        let records: Vec<RamaRecord> = (0..3)
            .map(|index| {
                let mut record = sample_record();
                record.oai_identifier = format!("oai::r{index}");
                record.title_clean = format!("Judul Contoh Energi {index}");
                record
            })
            .collect();
        write(&db, &records);

        // Rusak: hapus peta + isi indeks dengan sampah (meniru tulisan terpotong).
        db.with_conn(|conn| {
            conn.execute("DELETE FROM rama_fts_map", [])?;
            conn.execute("DELETE FROM rama_fts", [])?;
            Ok(())
        })
        .expect("rusak indeks");
        let broken = db
            .with_conn(|conn| {
                search(
                    conn,
                    "energi",
                    &SearchFilters::default(),
                    Page::default(),
                    false,
                )
            })
            .expect("cari rusak");
        assert_eq!(broken.total, 0, "indeks rusak: tidak ada hasil");

        let indexed = db.with_conn(reindex_fts).expect("reindex");
        assert_eq!(indexed, 3);
        let restored = db
            .with_conn(|conn| {
                search(
                    conn,
                    "energi",
                    &SearchFilters::default(),
                    Page::default(),
                    false,
                )
            })
            .expect("cari pulih");
        assert_eq!(restored.total, 3, "indeks pulih sepenuhnya");
        let stats = db.with_conn(|conn| statistics(conn)).expect("statistik");
        assert_eq!(stats.records_live, 3);
    }

    /// Set hasil `ListSets` harus dapat dibaca kembali (sebelumnya hanya ditulis, tak pernah dibaca).
    #[test]
    fn list_rama_sets_returns_sorted_rows() {
        let db = Database::open_in_memory().expect("db");
        let empty = db.with_conn(|conn| list_rama_sets(conn)).expect("kosong");
        assert!(
            empty.is_empty(),
            "belum disinkronkan = daftar kosong, bukan galat"
        );

        db.with_conn(|conn| {
            for (raw, decoded, kind, name) in [
                ("74797065733D746865736973", "types=thesis", "type", "Thesis"),
                ("7374617475733D707562", "status=pub", "status", "Published"),
                (
                    "7374617475733D756E707562",
                    "status=unpub",
                    "status",
                    "Unpublished",
                ),
                ("driver", "driver", "driver", "Driver"),
            ] {
                conn.execute(
                    "INSERT INTO rama_sets (set_spec_raw, set_spec_decoded, set_kind, set_name,
                     updated_at_ms) VALUES (?1, ?2, ?3, ?4, 1)",
                    rusqlite::params![raw, decoded, kind, name],
                )?;
            }
            Ok(())
        })
        .expect("isi set");

        let sets = db
            .with_conn(|conn| list_rama_sets(conn))
            .expect("daftar set");
        assert_eq!(sets.len(), 4);
        let kinds: Vec<&str> = sets.iter().map(|set| set.set_kind.as_str()).collect();
        assert_eq!(
            kinds,
            vec!["driver", "status", "status", "type"],
            "urut jenis"
        );
        assert_eq!(sets[1].set_name, "Published", "urut nama di dalam jenis");
        assert_eq!(sets[1].set_spec_decoded, "status=pub");
    }

    #[test]
    fn search_finds_record_and_respects_filters() {
        let db = Database::open_in_memory().expect("db");
        write(&db, &[sample_record()]);
        let page = db
            .with_conn(|conn| {
                search(
                    conn,
                    "energi",
                    &SearchFilters::default(),
                    Page::default(),
                    false,
                )
            })
            .expect("cari");
        assert_eq!(page.total, 1);
        assert_eq!(page.items[0].oai_identifier, "oai::3");

        let filters = SearchFilters {
            prodi_code: Some("99999".to_owned()),
            ..SearchFilters::default()
        };
        let page = db
            .with_conn(|conn| search(conn, "energi", &filters, Page::default(), false))
            .expect("cari");
        assert_eq!(page.total, 0);
    }

    /// Chip set RAMA (`list_rama_sets`) harus benar-benar menyaring hasil pencarian.
    #[test]
    fn search_filters_by_rama_set() {
        let db = Database::open_in_memory().expect("db");
        let mut published = sample_record();
        published.set_specs = vec!["status=pub".to_owned(), "driver".to_owned()];
        let mut unpublished = sample_record();
        unpublished.oai_identifier = "oai::4".to_owned();
        unpublished.set_specs = vec!["status=unpub".to_owned()];
        let mut setless = sample_record();
        setless.oai_identifier = "oai::5".to_owned();
        write(&db, &[published, unpublished, setless]);

        let all = db
            .with_conn(|conn| {
                search(
                    conn,
                    "energi",
                    &SearchFilters::default(),
                    Page::default(),
                    false,
                )
            })
            .expect("cari semua");
        assert_eq!(all.total, 3, "tanpa filter set: seluruh record");

        let only_pub = SearchFilters {
            set_spec: Some("status=pub".to_owned()),
            ..SearchFilters::default()
        };
        let page = db
            .with_conn(|conn| search(conn, "energi", &only_pub, Page::default(), false))
            .expect("cari set");
        assert_eq!(page.total, 1, "hanya record di set status=pub");
        assert_eq!(page.items[0].oai_identifier, "oai::3");

        let prefix = SearchFilters {
            set_spec: Some("status=pu".to_owned()),
            ..SearchFilters::default()
        };
        let page = db
            .with_conn(|conn| search(conn, "energi", &prefix, Page::default(), false))
            .expect("cari awalan");
        assert_eq!(page.total, 0, "kecocokan set harus utuh, bukan awalan");

        // Jalur daftar (query kosong, tanpa indeks FTS) juga wajib menghormati filter set.
        let page = db
            .with_conn(|conn| search(conn, "", &only_pub, Page::default(), false))
            .expect("cari daftar");
        assert_eq!(page.total, 1, "jalur daftar juga menyaring set");
    }

    /// Chip subjek (`list_subjects`) harus menyaring pencarian lewat `subject_code`.
    #[test]
    fn search_filters_by_subject_code() {
        let db = Database::open_in_memory().expect("db");
        let mut energi = sample_record();
        energi.subjects = vec![Subject {
            code: "energi".to_owned(),
            label: "Teknik Energi".to_owned(),
        }];
        let mut hukum = sample_record();
        hukum.oai_identifier = "oai::4".to_owned();
        hukum.subjects = vec![Subject {
            code: "hukum".to_owned(),
            label: "Ilmu Hukum".to_owned(),
        }];
        let mut tanpa_subjek = sample_record();
        tanpa_subjek.oai_identifier = "oai::5".to_owned();
        write(&db, &[energi, hukum, tanpa_subjek]);

        let semua = db
            .with_conn(|conn| {
                search(
                    conn,
                    "energi",
                    &SearchFilters::default(),
                    Page::default(),
                    false,
                )
            })
            .expect("cari semua");
        assert_eq!(semua.total, 3, "tanpa filter subjek: seluruh record");

        let filter = SearchFilters {
            subject_code: Some("energi".to_owned()),
            ..SearchFilters::default()
        };
        let page = db
            .with_conn(|conn| search(conn, "energi", &filter, Page::default(), false))
            .expect("cari subjek");
        assert_eq!(page.total, 1, "hanya record ber-subjek energi");
        assert_eq!(page.items[0].oai_identifier, "oai::3");

        // Label tidak boleh dipakai sebagai kunci filter.
        let label = SearchFilters {
            subject_code: Some("Teknik Energi".to_owned()),
            ..SearchFilters::default()
        };
        let page = db
            .with_conn(|conn| search(conn, "energi", &label, Page::default(), false))
            .expect("cari label");
        assert_eq!(page.total, 0, "filter memakai code, bukan label");

        let daftar = db
            .with_conn(|conn| search(conn, "", &filter, Page::default(), false))
            .expect("cari daftar");
        assert_eq!(daftar.total, 1, "jalur daftar juga menyaring subjek");
    }

    /// Drill-down dari `list_advisors` → daftar skripsi pembimbing itu.
    #[test]
    fn search_filters_by_advisor_name() {
        let db = Database::open_in_memory().expect("db");
        let mut pertama = sample_record();
        pertama.advisors = vec![PersonName {
            raw: "Daud, Muhammad".to_owned(),
            display: "Muhammad Daud".to_owned(),
        }];
        let mut kedua = sample_record();
        kedua.oai_identifier = "oai::4".to_owned();
        kedua.advisors = vec![PersonName {
            raw: "Muhammad Daud".to_owned(),
            display: "Muhammad Daud".to_owned(),
        }];
        let mut lain = sample_record();
        lain.oai_identifier = "oai::5".to_owned();
        lain.advisors = vec![PersonName {
            raw: "Siti Aminah".to_owned(),
            display: "Siti Aminah".to_owned(),
        }];
        write(&db, &[pertama, kedua, lain]);

        let semua = db
            .with_conn(|conn| {
                search(
                    conn,
                    "energi",
                    &SearchFilters::default(),
                    Page::default(),
                    false,
                )
            })
            .expect("cari semua");
        assert_eq!(semua.total, 3);

        // Huruf kecil & spasi pinggir harus tetap cocok (dinormalkan di sisi engine).
        let filter = SearchFilters {
            advisor_name: Some("  muhammad daud ".to_owned()),
            ..SearchFilters::default()
        };
        let page = db
            .with_conn(|conn| search(conn, "energi", &filter, Page::default(), false))
            .expect("cari pembimbing");
        assert_eq!(page.total, 2, "dua record berpembimbing sama");

        let tidak_ada = SearchFilters {
            advisor_name: Some("Profesor Tidak Ada".to_owned()),
            ..SearchFilters::default()
        };
        let page = db
            .with_conn(|conn| search(conn, "energi", &tidak_ada, Page::default(), false))
            .expect("cari pembimbing lain");
        assert_eq!(page.total, 0);

        let daftar = db
            .with_conn(|conn| search(conn, "", &filter, Page::default(), false))
            .expect("cari daftar");
        assert_eq!(daftar.total, 2, "jalur daftar juga menyaring pembimbing");
    }

    #[test]
    fn bookmarks_are_listed() {
        let db = Database::open_in_memory().expect("db");
        write(&db, &[sample_record()]);
        db.with_conn(|conn| toggle_bookmark(conn, "oai::3", 7))
            .expect("bookmark");
        let list = db
            .with_conn(|conn| list_bookmarks(conn, Page::default()))
            .expect("daftar");
        assert_eq!(list.len(), 1);
    }

    #[test]
    fn db06_bulk_insert_of_ten_thousand_records() {
        let db = Database::open_in_memory().expect("db");
        let records: Vec<RamaRecord> = (0..10_000)
            .map(|index| {
                let mut record = sample_record();
                record.oai_identifier = format!("oai::{index}");
                record.title_clean = format!("Judul Contoh Nomor {index}");
                record.eprint_id = Some(index as i64);
                record
            })
            .collect();
        let started = std::time::Instant::now();
        for chunk in records.chunks(500) {
            write(&db, chunk);
        }
        let elapsed = started.elapsed();
        assert!(elapsed.as_secs() < 120, "terlalu lambat: {elapsed:?}");
        let total = db.with_conn(|conn| count_records(conn)).expect("hitung");
        assert_eq!(total, 10_000);

        // DB-06: p95 latensi pencarian pada 10.000 record sintetis dicatat.
        let filters = SearchFilters::default();
        let mut samples: Vec<u128> = Vec::with_capacity(200);
        for index in 0..200 {
            let query = format!("Nomor {index}");
            let started = std::time::Instant::now();
            let page = db
                .with_conn(|conn| search(conn, &query, &filters, Page::default(), false))
                .expect("cari");
            samples.push(started.elapsed().as_micros());
            assert!(page.total <= 10_000);
        }
        samples.sort_unstable();
        let p95 = samples[(samples.len() * 95 / 100).min(samples.len() - 1)];
        println!("DB-06 p95 pencarian 10k record: {p95} us");
        assert!(p95 < 2_000_000, "p95 terlalu lambat: {p95} us");
    }

    #[test]
    fn attachments_are_preserved_across_upserts() {
        let db = Database::open_in_memory().expect("db");
        let mut record = sample_record();
        record.attachments = vec![RamaAttachment {
            id: None,
            doc_slot: Some(1),
            url: "https://rama.unimal.ac.id/id/eprint/3/1/cover.pdf".to_owned(),
            file_name: "cover.pdf".to_owned(),
            extension: "pdf".to_owned(),
            category: AttachmentCategory::Cover,
            access_rights: AccessRights::Public,
            local_path: None,
            local_size_bytes: None,
        }];
        write(&db, &[record.clone()]);
        db.with_conn(|conn| {
            conn.execute(
                "UPDATE rama_attachments SET local_path = '/tmp/cover.pdf' WHERE doc_slot = 1",
                [],
            )?;
            Ok(())
        })
        .expect("tandai unduhan");

        record.datestamp_utc = "2025-08-08T08:08:08Z".to_owned();
        write(&db, &[record]);
        let detail = db
            .with_conn(|conn| get_record(conn, "oai::3"))
            .expect("detail");
        assert_eq!(detail.attachments.len(), 1);
        assert_eq!(
            detail.attachments[0].local_path.as_deref(),
            Some("/tmp/cover.pdf")
        );
    }
}
