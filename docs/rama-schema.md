# RAMA Unimal — Skema Terverifikasi

Tanggal verifikasi: 2026-12-25 (fakta ground-truth BAB 4.1; verifikasi ulang sopan di M0 belum dijalankan dari sandbox — gunakan fakta 4.1).

- Software: EPrints 3.3.16, protocolVersion 2.0, repositoryName: RAMA Universitas Malikussaleh, adminEmail: rama.admin@unimal.ac.id.
- earliestDatestamp: 2022-12-09T08:07:33Z, granularity: YYYY-MM-DDThh:mm:ssZ.
- deletedRecord: persistent (header status=deleted tanpa metadata).
- metadataPrefix: uketd_dc (UTAMA), oai_dc (fallback). rdf DILARANG (mengekspos email/NIM).
- Base URL: https://rama.unimal.ac.id/cgi/oai2
- 9 quirk nyata ditangani di unimal-rama (lihat BAB 4.1): identifier oai::N, setSpec hex, department hanya di uketd_dc, field emas, language salah label, lampiran heterogen, teks kotor, status campuran, resumptionToken 24 jam.

## Verifikasi ulang (4.3)

| Endpoint | Hasil |
| :--- | :--- |
| ?verb=Identify | belum diverifikasi ulang (sandbox tidak menjangkau server; gunakan fakta 4.1) |
| ?verb=ListMetadataFormats | belum diverifikasi ulang |
| ?verb=ListSets | belum diverifikasi ulang |
| ?verb=ListRecords&metadataPrefix=uketd_dc | belum diverifikasi ulang |

Ketentuan: DILARANG meminta metadataPrefix=rdf. Respons nyata DILARANG disimpan mentah; fixture sintetis di fixtures/rama_oai_anon/.
