//! Parser XML streaming OAI-PMH 2.0 (`uketd_dc` utama, `oai_dc` fallback).
//!
//! Pencocokan dilakukan pada *local-name* sehingga prefix namespace apa pun
//! (`uketd_dc:`, `dcterms:`, `uketdterms:`, `dc:`) tetap terbaca.

use quick_xml::Reader;
use quick_xml::events::{BytesStart, Event};
use unimal_model::{
    AccessRights, AttachmentCategory, MetadataSource, PersonName, QualificationLevel,
    RamaAttachment, RamaRecord, RamaSet, StatusCode, Subject,
};

use crate::attachments;
use crate::error::RamaError;
use crate::sanitize;
use crate::setspec;

/// Batas kedalaman elemen.
const MAX_DEPTH: usize = 64;
/// Batas jumlah record per halaman.
const MAX_RECORDS: usize = 2_000;
/// Batas panjang teks satu elemen.
const MAX_ELEMENT_TEXT: usize = 256 * 1024;

/// Satu halaman respons OAI-PMH.
#[derive(Debug, Default, Clone)]
pub struct OaiPage {
    pub response_date: Option<String>,
    pub records: Vec<RamaRecord>,
    pub sets: Vec<RamaSet>,
    pub token: Option<String>,
    pub token_expires_at: Option<String>,
    pub error_code: Option<String>,
    pub skipped_records: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Target {
    ResponseDate,
    OaiIdentifier,
    Datestamp,
    HeaderSetSpec,
    Title,
    Creator,
    Advisor,
    Abstract,
    QualificationLevel,
    QualificationName,
    Department,
    Institution,
    RecordType,
    Subject,
    Issued,
    Date,
    IsReferencedBy,
    Identifier(String),
    AccessRights,
    Ignored,
    Token,
    SetName,
    SetSpec,
    Error,
}

#[derive(Debug)]
struct Capture {
    element: String,
    target: Target,
    buffer: String,
    truncated: bool,
}

#[derive(Debug, Default)]
struct RecBuilder {
    oai_identifier: Option<String>,
    datestamp: Option<String>,
    set_specs: Vec<String>,
    deleted: bool,
    title: Option<String>,
    creators: Vec<String>,
    advisors: Vec<String>,
    abstract_parts: Vec<String>,
    qualification_level: Option<String>,
    qualification_name: Option<String>,
    department: Option<String>,
    record_type: Option<String>,
    subjects: Vec<String>,
    issued: Option<String>,
    date: Option<String>,
    eprint_url: Option<String>,
    attachments: Vec<(String, Option<String>)>,
}

#[derive(Debug, Default)]
struct SetBuilder {
    spec: Option<String>,
    name: Option<String>,
}

fn local_name(raw: &str) -> String {
    let local = raw.rsplit(':').next().unwrap_or(raw);
    local.to_ascii_lowercase()
}

fn attr_value(start: &BytesStart<'_>, key: &str) -> Option<String> {
    for attribute in start.attributes().flatten() {
        let name = attribute.key.into_inner().to_ascii_lowercase();
        let local = name.rsplit(':').next().unwrap_or(&name);
        if local == key {
            return Some(attribute.value.as_ref().to_owned());
        }
    }
    None
}

fn xsi_type(start: &BytesStart<'_>) -> String {
    attr_value(start, "type")
        .unwrap_or_default()
        .to_ascii_lowercase()
}

fn resolve_general_ref(raw: &str) -> Option<String> {
    let trimmed = raw.trim_matches(';');
    if let Some(number) = trimmed.strip_prefix('#') {
        let (radix, digits) = if let Some(hex) = number.strip_prefix(['x', 'X']) {
            (16, hex)
        } else {
            (10, number)
        };
        let code = u32::from_str_radix(digits, radix).ok()?;
        return char::from_u32(code).map(|ch| ch.to_string());
    }
    match trimmed {
        "amp" => Some("&".to_owned()),
        "lt" => Some("<".to_owned()),
        "gt" => Some(">".to_owned()),
        "quot" => Some("\"".to_owned()),
        "apos" => Some("'".to_owned()),
        _ => None,
    }
}

/// Mengurai program studi dari nilai `<uketdterms:department>`.
#[must_use]
pub fn parse_department(raw: &str) -> (String, String) {
    let cleaned = raw.trim();
    if let Some(rest) = cleaned.strip_prefix("KODEPRODI")
        && let Some((code, name)) = rest.split_once('#')
    {
        let code = code.trim();
        let name = name.trim().replace('_', " ");
        if !code.is_empty() && !name.is_empty() {
            return (code.to_owned(), name);
        }
    }
    (
        sanitize::short_hash(cleaned),
        sanitize::clean_text(&cleaned.replace('_', " "), false),
    )
}

fn extract_url(text: &str) -> Option<String> {
    let cleaned = sanitize::clean_text(text, false);
    let position = cleaned.find("http")?;
    let tail = &cleaned[position..];
    let end = tail
        .find(|c: char| c.is_whitespace() || c == '>' || c == '"')
        .unwrap_or(tail.len());
    let url = tail[..end].trim_end_matches([',', '.', ';']).to_owned();
    if url.starts_with("https://") || url.starts_with("http://") {
        Some(url)
    } else {
        None
    }
}

fn build_attachment(url: &str, access: Option<String>) -> Option<RamaAttachment> {
    let upgraded = unimal_net::allowlist::upgrade_rama_scheme(url);
    if !upgraded.starts_with("https://") {
        return None;
    }
    let file_name = attachments::file_name_from_url(&upgraded);
    let extension = attachments::extension_of(&file_name);
    let category = attachments::classify(&file_name);
    let access_rights = match access.as_deref().map(str::trim) {
        Some(value) if value.eq_ignore_ascii_case("public") => AccessRights::Public,
        Some("") | None => AccessRights::Unknown,
        Some(_) => AccessRights::Restricted,
    };
    Some(RamaAttachment {
        id: None,
        doc_slot: attachments::parse_doc_slot(&upgraded),
        url: upgraded,
        file_name,
        extension,
        category,
        access_rights,
        local_path: None,
        local_size_bytes: None,
    })
}

impl RecBuilder {
    fn finish(self, source: MetadataSource, current_year: i32) -> Option<RamaRecord> {
        let oai_identifier = self.oai_identifier?;
        let datestamp_utc = self.datestamp?;
        let raw_title = self.title.unwrap_or_default();
        let title_raw = raw_title.clone();
        let title_clean = sanitize::clean_text(&raw_title, false);
        let title_is_ocr_noisy = sanitize::looks_letter_spaced(&title_clean);
        let abstract_raw = if self.abstract_parts.is_empty() {
            None
        } else {
            Some(self.abstract_parts.join("\n\n"))
        };
        let abstract_clean = abstract_raw
            .as_deref()
            .map(|text| sanitize::clean_text(text, true));

        let mut attachments: Vec<RamaAttachment> = Vec::new();
        for (raw_url, access) in &self.attachments {
            if let Some(url) = extract_url(raw_url)
                && let Some(attachment) = build_attachment(&url, access.clone())
                && !attachments
                    .iter()
                    .any(|existing| existing.url == attachment.url)
            {
                attachments.push(attachment);
            }
        }
        let categories: Vec<AttachmentCategory> = attachments
            .iter()
            .map(|attachment| attachment.category)
            .collect();
        let tier = attachments::tier_of(&categories);

        let status = setspec::extract_status(&self.set_specs);
        let mut subjects: Vec<Subject> = Vec::new();
        for label in &self.subjects {
            let cleaned = sanitize::clean_text(label, false);
            if cleaned.is_empty() {
                continue;
            }
            if !subjects.iter().any(|existing| existing.label == cleaned) {
                subjects.push(Subject {
                    code: cleaned.clone(),
                    label: cleaned,
                });
            }
        }
        for code in setspec::extract_subjects(&self.set_specs) {
            if !subjects.iter().any(|existing| existing.label == code) {
                subjects.push(Subject {
                    code: code.clone(),
                    label: code,
                });
            }
        }

        let (prodi_code, prodi_name) = match self.department.as_deref() {
            Some(raw) if !raw.trim().is_empty() => {
                let (code, name) = parse_department(raw);
                (Some(code), Some(name))
            }
            _ => (None, None),
        };

        let qualification_level = self
            .qualification_level
            .as_deref()
            .and_then(QualificationLevel::parse);
        let qualification_name = self.qualification_name.or_else(|| {
            self.qualification_level
                .filter(|_| qualification_level.is_none())
                .map(|raw| sanitize::clean_text(&raw, false))
        });

        let pub_year =
            sanitize::pub_year(self.issued.as_deref(), self.date.as_deref(), current_year);
        let eprint_id = self
            .eprint_url
            .as_deref()
            .and_then(eprint_id_from_url)
            .or_else(|| eprint_id_from(&oai_identifier));
        let eprint_url = self.eprint_url.clone().or_else(|| {
            Some(format!(
                "https://rama.unimal.ac.id/id/eprint/{}/",
                eprint_id?
            ))
        });

        let authors = self
            .creators
            .iter()
            .filter(|raw| !raw.trim().is_empty())
            .map(|raw| PersonName {
                raw: sanitize::safe_raw(raw),
                display: sanitize::display_name(raw),
            })
            .collect::<Vec<_>>();
        let advisors = self
            .advisors
            .iter()
            .filter(|raw| !raw.trim().is_empty())
            .map(|raw| PersonName {
                raw: sanitize::safe_raw(raw),
                display: sanitize::display_name(raw),
            })
            .collect::<Vec<_>>();

        let record_type = self
            .record_type
            .map(|raw| sanitize::clean_text(&raw, false))
            .filter(|raw| !raw.is_empty())
            .unwrap_or_else(|| "Thesis".to_owned());

        Some(RamaRecord {
            oai_identifier,
            eprint_id,
            datestamp_utc,
            is_deleted: self.deleted,
            status,
            record_type,
            qualification_level,
            qualification_name,
            prodi_code,
            prodi_name,
            title_raw,
            title_clean,
            title_is_ocr_noisy,
            abstract_raw,
            abstract_clean,
            authors,
            advisors,
            subjects,
            set_specs: self.set_specs,
            date_raw: self.date.map(|raw| sanitize::clean_text(&raw, false)),
            issued_raw: self.issued.map(|raw| sanitize::clean_text(&raw, false)),
            pub_year,
            eprint_url,
            attachments,
            tier,
            source,
            is_bookmarked: false,
        })
    }
}

fn eprint_id_from(identifier: &str) -> Option<i64> {
    identifier.rsplit("::").next()?.parse::<i64>().ok()
}

fn eprint_id_from_url(url: &str) -> Option<i64> {
    let marker = "/eprint/";
    let position = url.find(marker)?;
    let tail = &url[position + marker.len()..];
    let digits: String = tail.chars().take_while(char::is_ascii_digit).collect();
    digits.parse::<i64>().ok()
}

fn target_for(local: &str, in_header: bool, in_metadata: bool) -> Option<Target> {
    match local {
        "responsedate" => Some(Target::ResponseDate),
        "resumptiontoken" => Some(Target::Token),
        "error" => Some(Target::Error),
        "setname" => Some(Target::SetName),
        "setspec" if in_header => Some(Target::HeaderSetSpec),
        "setspec" => Some(Target::SetSpec),
        "identifier" if in_header => Some(Target::OaiIdentifier),
        "identifier" if in_metadata => Some(Target::Identifier(String::new())),
        "datestamp" => Some(Target::Datestamp),
        "title" if in_metadata => Some(Target::Title),
        "creator" if in_metadata => Some(Target::Creator),
        "advisor" if in_metadata => Some(Target::Advisor),
        "abstract" if in_metadata => Some(Target::Abstract),
        "qualificationlevel" if in_metadata => Some(Target::QualificationLevel),
        "qualificationname" if in_metadata => Some(Target::QualificationName),
        "department" if in_metadata => Some(Target::Department),
        "institution" if in_metadata => Some(Target::Institution),
        "type" if in_metadata => Some(Target::RecordType),
        "subject" if in_metadata => Some(Target::Subject),
        "issued" if in_metadata => Some(Target::Issued),
        "date" if in_metadata => Some(Target::Date),
        "isreferencedby" if in_metadata => Some(Target::IsReferencedBy),
        "accessrights" if in_metadata => Some(Target::AccessRights),
        "language" if in_metadata => Some(Target::Ignored),
        _ => None,
    }
}

fn apply_capture(
    capture: Capture,
    page: &mut OaiPage,
    record: &mut Option<RecBuilder>,
    set: &mut Option<SetBuilder>,
) {
    let _text_was_truncated = capture.truncated;
    let text = capture.buffer;
    let trimmed = text.trim().to_owned();
    match capture.target {
        Target::ResponseDate => {
            if page.response_date.is_none() && !trimmed.is_empty() {
                page.response_date = Some(trimmed);
            }
        }
        Target::Token => page.token = Some(text),
        Target::Error => {}
        Target::OaiIdentifier => {
            if let Some(builder) = record.as_mut()
                && builder.oai_identifier.is_none()
            {
                builder.oai_identifier = Some(trimmed);
            }
        }
        Target::Datestamp => {
            if let Some(builder) = record.as_mut()
                && builder.datestamp.is_none()
            {
                builder.datestamp = Some(trimmed);
            }
        }
        Target::HeaderSetSpec => {
            if let Some(builder) = record.as_mut()
                && !trimmed.is_empty()
            {
                builder.set_specs.push(trimmed);
            }
        }
        Target::Title => {
            if let Some(builder) = record.as_mut()
                && builder
                    .title
                    .as_ref()
                    .is_none_or(|existing| existing.trim().is_empty())
            {
                builder.title = Some(text);
            }
        }
        Target::Creator => {
            if let Some(builder) = record.as_mut()
                && !trimmed.is_empty()
            {
                builder.creators.push(text);
            }
        }
        Target::Advisor => {
            if let Some(builder) = record.as_mut()
                && !trimmed.is_empty()
            {
                builder.advisors.push(text);
            }
        }
        Target::Abstract => {
            if let Some(builder) = record.as_mut()
                && !trimmed.is_empty()
            {
                builder.abstract_parts.push(text);
            }
        }
        Target::QualificationLevel => {
            if let Some(builder) = record.as_mut()
                && builder.qualification_level.is_none()
            {
                builder.qualification_level = Some(trimmed);
            }
        }
        Target::QualificationName => {
            if let Some(builder) = record.as_mut()
                && builder.qualification_name.is_none()
            {
                builder.qualification_name = Some(trimmed);
            }
        }
        Target::Department => {
            if let Some(builder) = record.as_mut()
                && builder.department.is_none()
            {
                builder.department = Some(text);
            }
        }
        Target::Institution => {}
        Target::RecordType => {
            if let Some(builder) = record.as_mut()
                && builder.record_type.is_none()
            {
                builder.record_type = Some(text);
            }
        }
        Target::Subject => {
            if let Some(builder) = record.as_mut()
                && !trimmed.is_empty()
            {
                builder.subjects.push(text);
            }
        }
        Target::Issued => {
            if let Some(builder) = record.as_mut()
                && builder.issued.is_none()
            {
                builder.issued = Some(trimmed);
            }
        }
        Target::Date => {
            if let Some(builder) = record.as_mut()
                && builder.date.is_none()
            {
                builder.date = Some(trimmed);
            }
        }
        Target::IsReferencedBy => {
            if let Some(builder) = record.as_mut()
                && builder.eprint_url.is_none()
            {
                builder.eprint_url = extract_url(&text).filter(|url| url.contains("/eprint/"));
            }
        }
        Target::Identifier(xsi) => {
            if let Some(builder) = record.as_mut() {
                let is_uri = xsi.contains("uri");
                if is_uri || sanitize::clean_text(&text, false).starts_with("http") {
                    builder.attachments.push((text, None));
                }
            }
        }
        Target::AccessRights => {
            if let Some(builder) = record.as_mut()
                && let Some(entry) = builder.attachments.last_mut()
                && entry.1.is_none()
            {
                entry.1 = Some(trimmed);
            }
        }
        Target::Ignored => {}
        Target::SetName => {
            if let Some(builder) = set.as_mut()
                && builder.name.is_none()
            {
                builder.name = Some(trimmed);
            }
        }
        Target::SetSpec => {
            if let Some(builder) = set.as_mut()
                && builder.spec.is_none()
            {
                builder.spec = Some(trimmed);
            }
        }
    }
}

/// Mengurai satu halaman respons OAI-PMH.
pub fn parse_oai_page(
    xml: &str,
    source: MetadataSource,
    current_year: i32,
) -> Result<OaiPage, RamaError> {
    if xml.len() as u64 > unimal_net::limits::OAI_BODY_LIMIT {
        return Err(RamaError::TooLarge {
            limit: unimal_net::limits::OAI_BODY_LIMIT,
        });
    }
    let mut reader = Reader::from_str(xml);
    let mut page = OaiPage::default();
    let mut stack: Vec<String> = Vec::new();
    let mut capture: Option<Capture> = None;
    let mut record: Option<RecBuilder> = None;
    let mut set: Option<SetBuilder> = None;
    let mut root_seen = false;

    loop {
        let event = match reader.read_event() {
            Ok(event) => event,
            Err(err) => {
                return Err(RamaError::Xml {
                    context: err.to_string(),
                });
            }
        };
        match event {
            Event::Eof => {
                // Elemen yang belum tertutup berarti dokumen terpotong.
                if !stack.is_empty() {
                    return Err(RamaError::Xml {
                        context: "dokumen OAI-PMH terpotong".to_owned(),
                    });
                }
                break;
            }
            Event::Decl(_) => {}
            Event::PI(_) | Event::Comment(_) => {}
            Event::DocType(_) => {
                return Err(RamaError::Xml {
                    context: "DOCTYPE/entitas ditolak".to_owned(),
                });
            }
            Event::Start(start) => {
                let local = local_name(start.name().into_inner());
                if stack.is_empty() && !root_seen {
                    root_seen = true;
                    if local != "oai-pmh" {
                        return Err(RamaError::UnexpectedContent);
                    }
                }
                stack.push(local.clone());
                if stack.len() > MAX_DEPTH {
                    return Err(RamaError::TooLarge {
                        limit: MAX_DEPTH as u64,
                    });
                }
                start_element(
                    &start,
                    &local,
                    &stack,
                    &mut page,
                    &mut record,
                    &mut set,
                    &mut capture,
                )?;
            }
            Event::Empty(start) => {
                let local = local_name(start.name().into_inner());
                if stack.is_empty() && !root_seen {
                    root_seen = true;
                    if local != "oai-pmh" {
                        return Err(RamaError::UnexpectedContent);
                    }
                }
                stack.push(local.clone());
                start_element(
                    &start,
                    &local,
                    &stack,
                    &mut page,
                    &mut record,
                    &mut set,
                    &mut capture,
                )?;
                // Elemen kosong: langsung finalkan capture dengan buffer kosong.
                if let Some(finished) = capture.take() {
                    apply_capture(finished, &mut page, &mut record, &mut set);
                }
                stack.pop();
            }
            Event::End(_) => {
                let popped = stack.pop();
                if let Some(finished) = capture.take() {
                    let matches_element = popped
                        .as_deref()
                        .is_some_and(|name| name == finished.element.as_str());
                    if matches_element {
                        apply_capture(finished, &mut page, &mut record, &mut set);
                    } else {
                        capture = Some(finished);
                    }
                }
                if popped.as_deref() == Some("record") {
                    let pending_record = record.take();
                    if let Some(builder) = pending_record {
                        if page.records.len() >= MAX_RECORDS {
                            return Err(RamaError::TooLarge {
                                limit: MAX_RECORDS as u64,
                            });
                        }
                        let identifier = builder.oai_identifier.clone();
                        if identifier.is_none() || builder.datestamp.is_none() {
                            if let Some(identifier) = identifier {
                                page.skipped_records.push(identifier);
                            }
                        } else if builder.deleted {
                            let datestamp = builder.datestamp.clone().unwrap_or_default();
                            let identifier = builder.oai_identifier.clone().unwrap_or_default();
                            let mut tombstone = RamaRecord::tombstone(&identifier, &datestamp);
                            tombstone.source = source;
                            page.records.push(tombstone);
                        } else if let Some(built) = builder.finish(source, current_year) {
                            page.records.push(built);
                        }
                    }
                }
                if popped.as_deref() == Some("set") {
                    let pending_set = set.take();
                    if let Some(builder) = pending_set
                        && let Some(spec) = builder.spec
                    {
                        let decoded = setspec::decode_set_spec(&spec);
                        page.sets.push(RamaSet {
                            set_spec_raw: spec,
                            set_kind: setspec::classify_set_kind(&decoded).to_owned(),
                            set_spec_decoded: decoded,
                            set_name: builder.name.unwrap_or_default(),
                        });
                    }
                }
                if stack.is_empty() {
                    break;
                }
            }
            Event::Text(text) => {
                if let Some(active) = capture.as_mut() {
                    push_text(active, text.as_ref());
                }
            }
            Event::CData(data) => {
                if let Some(active) = capture.as_mut() {
                    push_text(active, data.as_ref());
                }
            }
            Event::GeneralRef(reference) => {
                let raw = reference.as_ref();
                match resolve_general_ref(raw) {
                    Some(resolved) => {
                        if let Some(active) = capture.as_mut() {
                            push_text(active, &resolved);
                        }
                    }
                    None => {
                        return Err(RamaError::Xml {
                            context: format!("entitas tidak dikenal: &{raw};"),
                        });
                    }
                }
            }
        }
    }

    if !root_seen {
        return Err(RamaError::UnexpectedContent);
    }
    Ok(page)
}

fn push_text(capture: &mut Capture, text: &str) {
    if capture.buffer.len() + text.len() > MAX_ELEMENT_TEXT {
        let room = MAX_ELEMENT_TEXT.saturating_sub(capture.buffer.len());
        let mut taken = 0;
        for ch in text.chars() {
            if taken + ch.len_utf8() > room {
                break;
            }
            capture.buffer.push(ch);
            taken += ch.len_utf8();
        }
        capture.truncated = true;
        return;
    }
    capture.buffer.push_str(text);
}

fn start_element(
    start: &BytesStart<'_>,
    local: &str,
    stack: &[String],
    page: &mut OaiPage,
    record: &mut Option<RecBuilder>,
    set: &mut Option<SetBuilder>,
    capture: &mut Option<Capture>,
) -> Result<(), RamaError> {
    let in_header = stack.iter().any(|name| name == "header");
    let in_metadata = stack.iter().any(|name| name == "metadata");

    match local {
        "record" => {
            let builder = RecBuilder {
                deleted: attr_value(start, "status")
                    .is_some_and(|status| status.eq_ignore_ascii_case("deleted")),
                ..RecBuilder::default()
            };
            *record = Some(builder);
        }
        // OAI-PMH menempelkan `status="deleted"` pada `<header>`, bukan `<record>`.
        "header" => {
            if let Some(builder) = record.as_mut()
                && attr_value(start, "status")
                    .is_some_and(|status| status.eq_ignore_ascii_case("deleted"))
            {
                builder.deleted = true;
            }
        }
        "set" => {
            *set = Some(SetBuilder::default());
        }
        "error" => {
            if let Some(code) = attr_value(start, "code")
                && page.error_code.is_none()
            {
                page.error_code = Some(code);
            }
        }
        _ => {}
    }

    if let Some(target) = target_for(local, in_header, in_metadata) {
        let target = match target {
            Target::Identifier(_) => Target::Identifier(xsi_type(start)),
            other => other,
        };
        if local == "resumptiontoken"
            && let Some(expires) = attr_value(start, "expirationdate")
        {
            page.token_expires_at = Some(expires);
        }
        *capture = Some(Capture {
            element: local.to_owned(),
            target,
            buffer: String::new(),
            truncated: false,
        });
    }
    Ok(())
}

/// Mengurai halaman `ListSets`.
pub fn parse_sets_page(xml: &str) -> Result<OaiPage, RamaError> {
    parse_oai_page(xml, MetadataSource::UketdDc, 2000)
}

/// Status publikasi dari `setSpec`, diekspos untuk tes.
#[must_use]
pub fn status_from_set_specs(set_specs: &[String]) -> StatusCode {
    setspec::extract_status(set_specs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use unimal_model::{AttachmentCategory, AttachmentTier, QualificationLevel};

    fn parse_fixture(xml: &str, source: MetadataSource) -> OaiPage {
        parse_oai_page(xml, source, 2026).expect("halaman valid")
    }

    #[test]
    fn pa01_s2_basic_record() {
        let page = parse_fixture(
            include_str!("../../../../fixtures/rama_oai_anon/uketd_s2_basic.xml"),
            MetadataSource::UketdDc,
        );
        assert_eq!(page.records.len(), 1);
        let record = &page.records[0];
        assert_eq!(record.oai_identifier, "oai::3");
        assert_eq!(record.eprint_id, Some(3));
        assert_eq!(record.qualification_level, Some(QualificationLevel::S2));
        assert_eq!(record.prodi_code.as_deref(), Some("21101"));
        assert_eq!(
            record.prodi_name.as_deref(),
            Some("S2 Teknik Energi Terbarukan")
        );
        assert_eq!(record.advisors.len(), 2);
        assert_eq!(record.attachments.len(), 1);
        assert_eq!(record.attachments[0].access_rights, AccessRights::Public);
        assert_eq!(record.title_clean, "Judul Contoh Energi & Lingkungan");
        assert_eq!(record.status, StatusCode::Published);
        assert_eq!(record.pub_year, Some(2025));
        assert_eq!(
            page.token.as_deref(),
            Some("metadataPrefix%3Duketd_dc%26offset%3D160")
        );
        assert_eq!(
            page.token_expires_at.as_deref(),
            Some("2026-01-02T00:00:00Z")
        );
    }

    #[test]
    fn pa02_deleted_header_produces_tombstone() {
        let page = parse_fixture(
            include_str!("../../../../fixtures/rama_oai_anon/uketd_deleted.xml"),
            MetadataSource::UketdDc,
        );
        assert_eq!(page.records.len(), 1);
        assert!(page.records[0].is_deleted);
        assert_eq!(page.records[0].oai_identifier, "oai::71");
        assert!(page.skipped_records.is_empty());
    }

    #[test]
    fn pa03_pa05_attachment_categories_and_slots() {
        let page = parse_fixture(
            include_str!("../../../../fixtures/rama_oai_anon/uketd_docx.xml"),
            MetadataSource::UketdDc,
        );
        let record = &page.records[0];
        assert_eq!(record.attachments.len(), 1);
        assert_eq!(record.attachments[0].category, AttachmentCategory::Chapter1);
        assert_eq!(record.attachments[0].extension, "docx");
        assert_eq!(record.attachments[0].doc_slot, Some(3));
        assert_eq!(record.tier, AttachmentTier::Partial);

        let page = parse_fixture(
            include_str!("../../../../fixtures/rama_oai_anon/uketd_reversed_slots.xml"),
            MetadataSource::UketdDc,
        );
        let record = &page.records[0];
        assert_eq!(record.attachments.len(), 2);
        assert_eq!(record.attachments[0].doc_slot, Some(2));
        assert_eq!(record.attachments[0].category, AttachmentCategory::Cover);
        assert_eq!(record.attachments[1].doc_slot, Some(1));
        assert_eq!(record.attachments[1].category, AttachmentCategory::FullText);
        assert_eq!(record.tier, AttachmentTier::FullPdf);
    }

    #[test]
    fn pa04_no_attachments_is_metadata_only() {
        let page = parse_fixture(
            include_str!("../../../../fixtures/rama_oai_anon/uketd_no_attach.xml"),
            MetadataSource::UketdDc,
        );
        assert_eq!(page.records[0].attachments.len(), 0);
        assert_eq!(page.records[0].tier, AttachmentTier::MetadataOnly);
    }

    #[test]
    fn pa11_oai_dc_fallback_separates_url_from_citation() {
        let page = parse_fixture(
            include_str!("../../../../fixtures/rama_oai_anon/uketd_oai_dc_fallback.xml"),
            MetadataSource::OaiDc,
        );
        let record = &page.records[0];
        assert_eq!(record.source, MetadataSource::OaiDc);
        assert_eq!(record.attachments.len(), 1);
        assert_eq!(
            record.attachments[0].url,
            "https://rama.unimal.ac.id/id/eprint/3/1/cover.pdf"
        );
    }

    #[test]
    fn pa12_doctype_with_entities_is_rejected() {
        let xml = r#"<?xml version="1.0"?>
<!DOCTYPE OAI-PMH [<!ENTITY xxe SYSTEM "file:///etc/passwd">]>
<OAI-PMH><ListRecords><record><header><identifier>oai::1</identifier>
<datestamp>2025-01-01T00:00:00Z</datestamp></header></record></ListRecords></OAI-PMH>"#;
        let err = parse_oai_page(xml, MetadataSource::UketdDc, 2026).expect_err("harus ditolak");
        assert!(matches!(err, RamaError::Xml { .. }));
    }

    #[test]
    fn pa13_truncated_xml_is_an_error() {
        let xml = r#"<OAI-PMH xmlns="http://www.openarchives.org/OAI/2.0/"><ListRecords><record>"#;
        let err = parse_oai_page(xml, MetadataSource::UketdDc, 2026).expect_err("harus gagal");
        assert!(matches!(err, RamaError::Xml { .. }));
    }

    #[test]
    fn pa14_html_page_is_unexpected_content() {
        let html = "<!DOCTYPE html><html><body>Pemeliharaan</body></html>";
        let err = parse_oai_page(html, MetadataSource::UketdDc, 2026).expect_err("html ditolak");
        assert!(matches!(
            err,
            RamaError::Xml { .. } | RamaError::UnexpectedContent
        ));
        let html_without_doctype = "<html><body>Maintenance</body></html>";
        let err = parse_oai_page(html_without_doctype, MetadataSource::UketdDc, 2026)
            .expect_err("html ditolak");
        assert!(matches!(err, RamaError::UnexpectedContent));
    }

    #[test]
    fn pa15_department_without_code_gets_stable_hash() {
        let (code, name) = parse_department("Teknik_Informatika");
        assert!(code.starts_with("h_"));
        assert_eq!(name, "Teknik Informatika");
        assert_eq!(code, parse_department("Teknik_Informatika").0);
    }

    #[test]
    fn entity_references_are_decoded() {
        let xml = r#"<OAI-PMH xmlns="http://www.openarchives.org/OAI/2.0/"><ListRecords><record>
<header><identifier>oai::12</identifier><datestamp>2025-01-01T00:00:00Z</datestamp></header>
<metadata><uketd_dc:uketddc xmlns:uketd_dc="x" xmlns:dc="y">
<dc:title>A &amp; B &#176;C</dc:title></uketd_dc:uketddc></metadata></record></ListRecords></OAI-PMH>"#;
        let page = parse_oai_page(xml, MetadataSource::UketdDc, 2026).expect("valid");
        assert_eq!(page.records[0].title_clean, "A & B °C");
    }

    #[test]
    fn unknown_entity_is_rejected() {
        let xml = r#"<OAI-PMH><ListRecords><record><header>
<identifier>oai::1</identifier><datestamp>2025-01-01T00:00:00Z</datestamp></header>
<metadata><title>&unknown;</title></metadata></record></ListRecords></OAI-PMH>"#;
        assert!(parse_oai_page(xml, MetadataSource::UketdDc, 2026).is_err());
    }

    #[test]
    fn pa06_all_doc_slots_are_read() {
        let xml = r#"<OAI-PMH><ListRecords><record><header>
<identifier>oai::6</identifier><datestamp>2025-02-02T00:00:00Z</datestamp>
<setSpec>7374617475733D707562</setSpec></header>
<metadata><uketd_dc:uketddc xmlns:uketd_dc="x" xmlns:dc="y">
<dc:title xmlns:dc="y">Judul Slot</dc:title>
<dc:identifier xsi:type="dcterms:URI" xmlns:xsi="z">https://rama.unimal.ac.id/id/eprint/6/1/cover.pdf</dc:identifier>
<dc:identifier xsi:type="dcterms:URI" xmlns:xsi="z">https://rama.unimal.ac.id/id/eprint/6/3/bab-i.pdf</dc:identifier>
<dc:identifier xsi:type="dcterms:URI" xmlns:xsi="z">https://rama.unimal.ac.id/id/eprint/6/4/daftar-pustaka.pdf</dc:identifier>
<dc:identifier xsi:type="dcterms:URI" xmlns:xsi="z">https://rama.unimal.ac.id/id/eprint/6/5/abstrak.pdf</dc:identifier>
</uketd_dc:uketddc></metadata></record></ListRecords></OAI-PMH>"#;
        let page = parse_oai_page(xml, MetadataSource::UketdDc, 2026).expect("valid");
        let slots: Vec<Option<u32>> = page.records[0]
            .attachments
            .iter()
            .map(|attachment| attachment.doc_slot)
            .collect();
        assert_eq!(slots, vec![Some(1), Some(3), Some(4), Some(5)]);
        let categories: Vec<AttachmentCategory> = page.records[0]
            .attachments
            .iter()
            .map(|attachment| attachment.category)
            .collect();
        assert_eq!(
            categories,
            vec![
                AttachmentCategory::Cover,
                AttachmentCategory::Chapter1,
                AttachmentCategory::References,
                AttachmentCategory::Abstract,
            ]
        );
        assert_eq!(page.records[0].tier, AttachmentTier::Partial);
    }

    #[test]
    fn pa07_unpublished_status_is_stored() {
        let xml = r#"<OAI-PMH><ListRecords><record><header>
<identifier>oai::7</identifier><datestamp>2025-01-01T00:00:00Z</datestamp>
<setSpec>7374617475733D756E707562</setSpec></header>
<metadata><uketd_dc:uketddc xmlns:uketd_dc="x"><dc:title xmlns:dc="y">Judul</dc:title></uketd_dc:uketddc></metadata>
</record></ListRecords></OAI-PMH>"#;
        let page = parse_oai_page(xml, MetadataSource::UketdDc, 2026).expect("valid");
        assert_eq!(page.records[0].status, StatusCode::Unpublished);
    }

    #[test]
    fn language_field_is_ignored() {
        let xml = r#"<OAI-PMH><ListRecords><record><header>
<identifier>oai::9</identifier><datestamp>2025-01-01T00:00:00Z</datestamp></header>
<metadata><uketd_dc:uketddc xmlns:uketd_dc="x" xmlns:dc="y">
<dc:title>Judul</dc:title><dc:language>en</dc:language></uketd_dc:uketddc></metadata>
</record></ListRecords></OAI-PMH>"#;
        let page = parse_oai_page(xml, MetadataSource::UketdDc, 2026).expect("valid");
        assert_eq!(page.records[0].title_clean, "Judul");
        assert!(page.records[0].subjects.is_empty());
    }

    #[test]
    fn sets_page_is_parsed_with_hex_decoding() {
        let xml = r#"<OAI-PMH><ListSets><set>
<setSpec>7374617475733D707562</setSpec><setName>Published</setName></set>
<set><setSpec>driver</setSpec><setName>Driver</setName></set>
</ListSets></OAI-PMH>"#;
        let page = parse_sets_page(xml).expect("valid");
        assert_eq!(page.sets.len(), 2);
        assert_eq!(page.sets[0].set_spec_decoded, "status=pub");
        assert_eq!(page.sets[0].set_kind, "status");
        assert_eq!(page.sets[1].set_kind, "driver");
    }

    #[test]
    fn error_pages_report_codes() {
        let xml = r#"<OAI-PMH><error code="badResumptionToken">Token tidak sah</error></OAI-PMH>"#;
        let page = parse_oai_page(xml, MetadataSource::UketdDc, 2026).expect("valid");
        assert_eq!(page.error_code.as_deref(), Some("badResumptionToken"));

        let xml = r#"<OAI-PMH><error code="noRecordsMatch"/></OAI-PMH>"#;
        let page = parse_oai_page(xml, MetadataSource::UketdDc, 2026).expect("valid");
        assert_eq!(page.error_code.as_deref(), Some("noRecordsMatch"));
    }

    #[test]
    fn hostile_details_never_panic() {
        let cases = [
            "",
            "<OAI-PMH>",
            "<OAI-PMH></OAI-PMH>",
            "<OAI-PMH><ListRecords><record><header/></record></ListRecords></OAI-PMH>",
            "<OAI-PMH><ListRecords><record><header><identifier>oai::1</identifier>\
<datestamp>2025-01-01T00:00:00Z</datestamp></header><metadata><title>\
</title></metadata></record></ListRecords></OAI-PMH>",
        ];
        for xml in cases {
            let _ = parse_oai_page(xml, MetadataSource::UketdDc, 2026);
        }
    }

    #[test]
    fn record_without_identifier_is_skipped_not_fatal() {
        let xml = r#"<OAI-PMH><ListRecords><record><header>
<datestamp>2025-01-01T00:00:00Z</datestamp></header></record></ListRecords></OAI-PMH>"#;
        let page = parse_oai_page(xml, MetadataSource::UketdDc, 2026).expect("valid");
        assert!(page.records.is_empty());
    }
}
