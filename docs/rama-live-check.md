# Verifikasi Langsung RAMA — `https://rama.unimal.ac.id/cgi/oai2`

Tanggal: **2026-12-25** · Metode: `cargo run -p unimal-rama --example live_probe --locked`
(GitHub Actions, Ubuntu, TLS `rustls` + `webpki-roots` lewat factory `unimal-net/src/tls.rs`)
Run: **`51793397514`** (success) — sebelumnya `51792991245` memberi angka identik.

Aturan yang dipatuhi saat probe:

- satu permintaan per endpoint, jeda `1500 ms` (CORE-HC-08);
- **tidak pernah** meminta `metadataPrefix=rdf` (CORE-HC-02) — `MetadataPrefix` hanya punya
  varian `UketdDc` dan `OaiDc`, sehingga permintaan itu tidak dapat dibentuk;
- keluaran hanya **agregat**: tidak ada judul, penulis, NIM, email, maupun isi record yang
  dicetak atau disimpan (CORE-HC-03, BAB 4.3 "respons nyata DILARANG disimpan mentah").

## Hasil (verbatim dari log CI)

```text
LIVE identify https_status=200
LIVE identify bytes=2494
LIVE identify repository_name_ok=true
LIVE identify eprints_ok=true
LIVE identify protocol_2_0_ok=true
LIVE identify granularity=YYYY-MM-DDThh:mm:ssZ
LIVE identify deletedRecord=persistent
LIVE identify earliestDatestamp=2022-12-09T08:07:33Z
LIVE metadata_formats body_nonempty=true
LIVE metadata_formats has_uketd_dc=true
LIVE metadata_formats has_oai_dc=true
LIVE metadata_formats mentions_rdf=true
LIVE list_sets count=282
LIVE list_sets token_present=false
LIVE list_sets hex_like=43/282
LIVE list_sets decoded_sample=["status=inpress", "status=unpub", "status=submitted"]
LIVE list_records bytes=400887
LIVE list_records records=100
LIVE list_records attachments=379
LIVE list_records attachments_with_slot=379
LIVE list_records token_present=true
LIVE list_records error_code=none
LIVE list_records skipped=0
LIVE done
```

## Kesesuaian dengan ground-truth BAB 4.1 (wajib M0/4.3)

| Fakta 4.1 | Hasil probe 2026-12-25 | Status |
| :--- | :--- | :--- |
| `protocolVersion: 2.0` | `<protocolVersion>2.0</protocolVersion>` | ✅ sama |
| `repositoryName: RAMA Universitas Malikussaleh` | ditemukan di `Identify` | ✅ sama |
| Software `EPrints 3.3.16` | penanda `EPrints` ada di `Identify` | ✅ sama |
| `granularity: YYYY-MM-DDThh:mm:ssZ` | `YYYY-MM-DDThh:mm:ssZ` | ✅ sama |
| `earliestDatestamp: 2022-12-09T08:07:33Z` | `2022-12-09T08:07:33Z` | ✅ sama |
| `metadataPrefix=uketd_dc` tersedia | `has_uketd_dc=true` | ✅ sama |
| `oai_dc` tersedia sebagai fallback | `has_oai_dc=true` | ✅ sama |
| Pola `setSpec` hex masih berlaku | 43 dari 282 set berupa hex; contoh ter-decode `status=inpress`, `status=unpub`, `status=submitted` | ✅ sama |
| Halaman `ListRecords` + `resumptionToken` | 100 record, 379 lampiran (semua punya `docSlot`), token ada | ✅ sama |

**Catatan tambahan yang ditemukan probe:**

1. `deletedRecord=persistent` — klien **tidak** boleh berasumsi `transient`; hapus-lokal hanya terjadi bila
   header record benar-benar memuat `status="deleted"` (sudah diuji oleh `pa02_deleted_header_produces_tombstone`).
2. `ListMetadataFormats` **memang menawarkan `rdf`** di server. Ini memperkuat alasan CORE-HC-02: kita tidak
   pernah memintanya, dan tipe enum membuat permintaan itu mustahil dibentuk — bukan sekadar "tidak dipakai".
3. `ListSets` mengembalikan 282 set tanpa token; mayoritas set berupa subjek bebas (bukan hex), sehingga
   decoder hex wajib bersifat *passthrough* untuk nilai non-hex (diuji `property_decode_set_spec_never_panics`).

## Yang belum tercakup probe ini

- **Perangkat nyata** (Android arm64 / Windows): probe berjalan di runner Linux. Handshake TLS, parsing,
  dan kuota sudah terbukti; integrasi `.so` + JNI/UniFFI tetap perlu uji perangkat oleh AGENT-UI/pemilik repo.
- **Login Portal**: Portal berjalan di HTTP polos dan strukturnya belum punya sampel tersensor; status tetap
  `UnverifiedDefault` (jujur, lihat `docs/security.md` §4.5).
- **Unduhan lampiran nyata**: `dl*` hanya diuji dengan mock + kuota; mengunduh PDF asli akan menambah beban
  server tanpa manfaat verifikasi tambahan.
