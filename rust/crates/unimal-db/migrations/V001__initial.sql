CREATE TABLE IF NOT EXISTS schema_migrations (
    version         INTEGER PRIMARY KEY,
    name            TEXT    NOT NULL,
    checksum_sha256 TEXT    NOT NULL,
    applied_at_ms   INTEGER NOT NULL
) STRICT;

-- 1. Sets dari ListSets (hex-decoded!)
CREATE TABLE IF NOT EXISTS rama_sets (
    set_spec_raw     TEXT    PRIMARY KEY,                 -- mis. '7375626A656374733D54:544B' atau 'driver'
    set_spec_decoded TEXT    NOT NULL,                    -- mis. 'subjects=T:TK'
    set_kind         TEXT    NOT NULL CHECK (set_kind IN ('status','subject','type','driver','other')),
    set_name         TEXT    NOT NULL,
    updated_at_ms   INTEGER NOT NULL
) STRICT;

-- 2. Katalog Program Studi hasil parsing <uketdterms:department>
CREATE TABLE IF NOT EXISTS rama_departments (
    code            TEXT    PRIMARY KEY,                  -- mis. '21101' (atau hash stabil jika tanpa kode)
    display_name    TEXT    NOT NULL,                     -- mis. 'S2 Teknik Energi Terbarukan'
    raw_value       TEXT    NOT NULL,                     -- mis. 'KODEPRODI21101#S2_Teknik_Energi_Terbarukan'
    record_count    INTEGER NOT NULL DEFAULT 0
) STRICT;

-- 3. Record RAMA Unimal (hasil harvest uketd_dc — TANPA email/NIM dari rdf!)
CREATE TABLE IF NOT EXISTS rama_records (
    oai_identifier      TEXT    PRIMARY KEY,              -- mis. 'oai::3'
    eprint_id           INTEGER,                          -- mis. 3
    datestamp_utc       TEXT    NOT NULL,                 -- YYYY-MM-DDThh:mm:ssZ
    is_deleted          INTEGER NOT NULL DEFAULT 0 CHECK (is_deleted IN (0, 1)),
    status_code         TEXT    NOT NULL DEFAULT 'unknown'
                        CHECK (status_code IN ('pub','unpub','submitted','inpress','unknown')),
    record_type         TEXT    NOT NULL DEFAULT 'Thesis',
    qualification_level TEXT,                             -- 'D3'|'S1'|'S2'|'S3'|NULL
    qualification_name  TEXT,
    prodi_code          TEXT    REFERENCES rama_departments(code) ON DELETE SET NULL,
    prodi_name          TEXT,
    institution         TEXT    DEFAULT 'Universitas Malikussaleh',
    title_raw           TEXT    NOT NULL DEFAULT '',
    title_clean         TEXT    NOT NULL DEFAULT '',      -- normalisasi spasi & U+F0B0
    title_is_ocr_noisy  INTEGER NOT NULL DEFAULT 0 CHECK (title_is_ocr_noisy IN (0, 1)),
    abstract_raw        TEXT,
    abstract_clean      TEXT,
    authors_json        TEXT    NOT NULL DEFAULT '[]',    -- [{raw, display}] (tanpa email!)
    advisors_json       TEXT    NOT NULL DEFAULT '[]',    -- [{raw, display}]
    subjects_json       TEXT    NOT NULL DEFAULT '[]',    -- [{code, label}]
    set_specs_json      TEXT    NOT NULL DEFAULT '[]',
    date_raw            TEXT,                             -- '2015' | '2021-08' | '2021-08-28'
    issued_raw          TEXT,
    pub_year            INTEGER,
    eprint_url          TEXT,                             -- https://rama.unimal.ac.id/id/eprint/3/
    has_full_text       INTEGER NOT NULL DEFAULT 0 CHECK (has_full_text IN (0, 1)),
    attachment_tier     TEXT    NOT NULL DEFAULT 'metadata_only'
                        CHECK (attachment_tier IN ('full_pdf', 'partial', 'metadata_only')),
    metadata_source     TEXT    NOT NULL DEFAULT 'uketd_dc'
                        CHECK (metadata_source IN ('uketd_dc', 'oai_dc')),
    is_bookmarked       INTEGER NOT NULL DEFAULT 0 CHECK (is_bookmarked IN (0, 1)),
    bookmarked_at_ms    INTEGER,
    harvested_at_ms     INTEGER NOT NULL
) STRICT;

CREATE INDEX IF NOT EXISTS idx_rama_status_year ON rama_records(is_deleted, status_code, pub_year DESC);
CREATE INDEX IF NOT EXISTS idx_rama_prodi ON rama_records(is_deleted, prodi_code);
CREATE INDEX IF NOT EXISTS idx_rama_qual ON rama_records(is_deleted, qualification_level);
CREATE INDEX IF NOT EXISTS idx_rama_bookmark ON rama_records(is_bookmarked, bookmarked_at_ms DESC);
CREATE INDEX IF NOT EXISTS idx_rama_eprint ON rama_records(eprint_id);

-- 4. Lampiran PDF / DOCX per record RAMA
CREATE TABLE IF NOT EXISTS rama_attachments (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    oai_identifier  TEXT    NOT NULL REFERENCES rama_records(oai_identifier) ON DELETE CASCADE,
    doc_slot        INTEGER,                              -- bisa lompat/terbalik!
    url             TEXT    NOT NULL,
    file_name       TEXT    NOT NULL,                     -- URL-decoded + sanitized
    extension       TEXT    NOT NULL,                     -- 'pdf'|'docx'|'doc'|'other'
    category        TEXT    NOT NULL CHECK (category IN (
                        'cover', 'abstract', 'chapter_1', 'references',
                        'full_text', 'guide', 'other'
                    )),
    access_rights   TEXT    NOT NULL DEFAULT 'unknown'
                    CHECK (access_rights IN ('public','restricted','unknown')),
    local_path      TEXT,                                 -- terisi bila sudah diunduh
    local_size_bytes INTEGER,
    sha256_hex      TEXT,
    last_accessed_ms INTEGER,
    UNIQUE (oai_identifier, url)
) STRICT;

CREATE INDEX IF NOT EXISTS idx_att_lru ON rama_attachments(last_accessed_ms) WHERE local_path IS NOT NULL;

-- 5. Peta rowid stabil untuk FTS5 (hapus/perbarui tanpa memindai seluruh indeks)
CREATE TABLE IF NOT EXISTS rama_fts_map (
    docid           INTEGER PRIMARY KEY,
    oai_identifier  TEXT    NOT NULL UNIQUE REFERENCES rama_records(oai_identifier) ON DELETE CASCADE
) STRICT;

CREATE VIRTUAL TABLE IF NOT EXISTS rama_fts USING fts5(
    oai_identifier UNINDEXED,
    title_clean,
    abstract_clean,
    authors_text,
    advisors_text,                                        -- bentuk asli + swapped tanpa koma!
    prodi_name,
    subjects_text,
    tokenize = 'unicode61 remove_diacritics 2'
);

-- 6. State harvester OAI-PMH (pause/resume + incremental sync!)
CREATE TABLE IF NOT EXISTS rama_sync_state (
    id                        INTEGER PRIMARY KEY CHECK (id = 1),
    metadata_prefix           TEXT    NOT NULL DEFAULT 'uketd_dc'
                              CHECK (metadata_prefix IN ('uketd_dc','oai_dc')),
    last_complete_datestamp   TEXT,                       -- watermark untuk `&from=`
    active_mode               TEXT    CHECK (active_mode IN ('quick_recent','full','incremental')),
    active_list_started_at_utc TEXT,                      -- responseDate halaman pertama
    active_resumption_token   TEXT,
    token_expires_at_utc      TEXT,
    pages_fetched_session     INTEGER NOT NULL DEFAULT 0,
    records_total_indexed     INTEGER NOT NULL DEFAULT 0,
    complete_list_size        INTEGER,
    last_sync_at_ms           INTEGER,
    last_error                TEXT
) STRICT;
INSERT OR IGNORE INTO rama_sync_state (id) VALUES (1);

-- 7. Cache offline Portal Akademik
CREATE TABLE IF NOT EXISTS portal_snapshots (
    kind            TEXT    PRIMARY KEY CHECK (kind IN ('profile_summary', 'schedule', 'krs', 'khs_list', 'transcript')),
    payload_json    TEXT    NOT NULL,
    source_is_https INTEGER NOT NULL DEFAULT 0 CHECK (source_is_https IN (0, 1)),
    parser_mode     TEXT    NOT NULL CHECK (parser_mode IN ('verified_native', 'unverified_custom', 'imported_manual')),
    fetched_at_ms   INTEGER NOT NULL
) STRICT;

-- 8. Riwayat notifikasi perubahan nilai KHS (lokal!)
CREATE TABLE IF NOT EXISTS portal_grade_events (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    semester_label  TEXT    NOT NULL,
    course_code     TEXT    NOT NULL,
    course_name     TEXT    NOT NULL,
    old_grade       TEXT,
    new_grade       TEXT    NOT NULL,
    is_read         INTEGER NOT NULL DEFAULT 0 CHECK (is_read IN (0, 1)),
    detected_at_ms  INTEGER NOT NULL
) STRICT;

CREATE INDEX IF NOT EXISTS idx_grade_unread ON portal_grade_events(is_read, detected_at_ms DESC);

-- 9. Skenario simulasi IPK What-If
CREATE TABLE IF NOT EXISTS gpa_scenarios (
    id              TEXT    PRIMARY KEY,
    label           TEXT    NOT NULL,
    courses_json    TEXT    NOT NULL,                     -- [{name, sks, grade_letter, is_retake}]
    updated_at_ms   INTEGER NOT NULL
) STRICT;

-- 10. Pengaturan lokal (tanpa password plaintext!)
CREATE TABLE IF NOT EXISTS app_settings (
    key             TEXT    PRIMARY KEY,
    value_json      TEXT    NOT NULL,
    updated_at_ms   INTEGER NOT NULL
) STRICT;
INSERT OR IGNORE INTO app_settings (key, value_json, updated_at_ms) VALUES
    ('rama_delay_ms', '1500', 0),
    ('rama_default_published_only', 'true', 0),
    ('rama_pdf_cache_quota_bytes', '1073741824', 0),      -- 1 GiB LRU
    ('portal_allow_insecure_http', 'false', 0),           -- user harus menyetujui sadar!
    ('class_reminder_minutes_before', '15', 0),
    ('gpa_scale_preset', '"indonesia_default"', 0);
