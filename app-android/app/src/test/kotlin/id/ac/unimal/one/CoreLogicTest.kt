package id.ac.unimal.one.core

import id.ac.unimal.one.ui.viewmodel.SelectorKind
import id.ac.unimal.one.ui.viewmodel.SelectorStatus
import id.ac.unimal.one.ui.webview.CampusAllowlist
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** Uji JVM murni (tanpa Android): parsing JSON, allowlist, format, gerbang. */
class CoreLogicTest {

    @Test
    fun `search hits parse slim hit fields`() {
        // SearchHit engine memang slim (tanpa authors/prodi_code): field itu
        // hanya ada pada RamaRecord detail.
        val json = """
        {"items":[{"oai_identifier":"oai:x:1","title_clean":"Analisis","pub_year":2025,
          "prodi_name":"Teknik Informatika","snippet":"...…","score":0.9}],
         "total":1,"has_more":false}
        """.trimIndent()
        val page = SchedulePayloads.json.decodeFromString(SearchPage.serializer(), json)
        assertEquals(1L, page.total)
        assertEquals("Analisis", page.items[0].titleClean)
        assertEquals("Teknik Informatika", page.items[0].prodiName)
        assertEquals(2025, page.items[0].pubYear)
        assertFalse(page.hasMore)
    }

    @Test
    fun `record detail parses attachments and advisor`() {
        val json = """
        {"oai_identifier":"oai:x:2","title_clean":"T","title_raw":"T raw","status":"published",
         "source":"uketd_dc","qualification_level":"S1","prodi_code":"SI","prodi_name":"Sistem Informasi",
         "authors":[{"display":"Citra"}],"advisors":[{"display":"Dosen A","key":"DOSENA"}],
         "abstract_clean":"Abstrak","subjects":[{"code":"621","label":"Komputasi"}],
         "attachments":[{"id":7,"url":"https://rama.unimal.ac.id/7.pdf","file_name":"bab1.pdf",
           "category":"chapter_1","access_rights":"public","mime":"application/pdf",
           "size_bytes":123,"local_path":"/data/x/bab1.pdf","local_size_bytes":123,
           "download_state":"downloaded","extension":"pdf"}],
         "tier":"full_pdf","is_bookmarked":true,"eprint_url":"https://rama.unimal.ac.id/2"}
        """.trimIndent()
        val rec = SchedulePayloads.json.decodeFromString(RamaRecord.serializer(), json)
        assertEquals(1, rec.attachments.size)
        assertEquals(7L, rec.attachments[0].id)
        assertEquals("chapter_1", rec.attachments[0].category)
        assertTrue(rec.isBookmarked)
        assertEquals("Dosen A", rec.advisors[0].display)
    }

    @Test
    fun `schedules parse from snapshot payload`() {
        val snapshots = listOf(
            PortalSnapshot(
                kind = "schedule",
                fetchedAtMs = 1,
                sourceIsHttps = true,
                payloadJson = """[{"day":"senin","start_minute":480,"end_minute":580,"course_name":"Algo","room":"A1","lecturer":"Dr X"}]""",
                parserMode = "default",
            ),
        )
        val entries = SchedulePayloads.schedules(snapshots)
        assertEquals(1, entries.size)
        assertEquals("senin", entries[0].day)
        assertEquals("Algo", entries[0].courseName)
    }

    @Test
    fun `khs tuple parses courses and ips`() {
        val snapshots = listOf(
            PortalSnapshot(
                kind = "khs",
                fetchedAtMs = 2,
                sourceIsHttps = true,
                payloadJson = """[[{"code":"IF101","name":"Algoritma","sks":3,"grade_letter":"A"}],3.75]""",
                parserMode = "default",
            ),
        )
        val (courses, ips) = SchedulePayloads.khs(snapshots)
        assertEquals(1, courses.size)
        assertEquals("A", courses[0].gradeLetter)
        assertEquals(3.75, ips!!, 0.0001)
    }

    @Test
    fun `campus allowlist accepts only unimal hosts`() {
        assertTrue(CampusAllowlist.isAllowedCampusUrl("https://portal.unimal.ac.id/index.php"))
        assertTrue(CampusAllowlist.isAllowedCampusUrl("http://rama.unimal.ac.id"))
        assertTrue(CampusAllowlist.isAllowedCampusUrl("https://unimal.ac.id"))
        assertTrue(CampusAllowlist.isAllowedCampusUrl("https://portal.unimal.ac.id:8080/x"))
        assertFalse(CampusAllowlist.isAllowedCampusUrl("https://evil.com"))
        assertFalse(CampusAllowlist.isAllowedCampusUrl("https://portal.unimal.ac.id.evil.com"))
        assertFalse(CampusAllowlist.isAllowedCampusUrl("file:///etc/passwd"))
        assertFalse(CampusAllowlist.isAllowedCampusUrl("javascript:alert(1)"))
        assertFalse(CampusAllowlist.isAllowedCampusUrl(null))
        assertFalse(CampusAllowlist.isAllowedCampusUrl(""))
        assertTrue(CampusAllowlist.isPortalUrl("https://portal.unimal.ac.id"))
        assertFalse(CampusAllowlist.isPortalUrl("https://rama.unimal.ac.id"))
    }

    @Test
    fun `error localizer maps exception names`() {
        assertEquals("E_NETWORK", ErrorLocalizer.codeForExceptionSimpleName("IOException"))
        assertEquals("E_TLS", ErrorLocalizer.codeForExceptionSimpleName("SSLPeerUnverifiedException"))
        assertEquals("E_INTERNAL", ErrorLocalizer.codeForExceptionSimpleName("SomethingElse"))
    }

    @Test
    fun `formatters use id grouping`() {
        val locale = java.util.Locale.forLanguageTag("id-ID")
        assertEquals("1.234.567", Formatters.groupInt(1234567L, locale))
        assertTrue(Formatters.groupInt(1234567L, java.util.Locale.US).contains("1,234,567"))
        val bytes = Formatters.formatBytes(1536L, locale)
        assertNotNull(bytes)
        val gpa = Formatters.formatGpa(3.756, locale)
        assertTrue(gpa.contains("3,76") || gpa.contains("3.76"))
    }

    @Test
    fun `gpa input validates sks range and grades`() {
        val good = GpaInput.rowsToCourses(
            listOf(GpaRowUi(name = "Algoritma", sksText = "3", grade = "A")),
        )
        assertTrue(good.isSuccess)
        assertEquals(3L, good.getOrThrow()[0].sks)
        val badSks = GpaInput.rowsToCourses(
            listOf(GpaRowUi(name = "X", sksText = "13", grade = "B")),
        )
        assertTrue(badSks.isFailure)
        val noGrade = GpaInput.rowsToCourses(
            listOf(GpaRowUi(name = "X", sksText = "2", grade = "")),
        )
        assertTrue(noGrade.isFailure)
    }

    @Test
    fun `http warning gate only warns once per session`() {
        HttpWarningGate.resetForTesting()
        assertFalse(HttpWarningGate.shouldWarn(false))
        assertTrue(HttpWarningGate.shouldWarn(true))
        assertFalse(HttpWarningGate.shouldWarn(true))
        HttpWarningGate.acknowledge()
        assertFalse(HttpWarningGate.shouldWarn(true))
        HttpWarningGate.resetForTesting()
        assertTrue(HttpWarningGate.shouldWarn(true))
    }

    @Test
    fun `rama filter builder maps published only`() {
        val filters = id.ac.unimal.one.ui.viewmodel.RamaFilters.buildFilters(
            id.ac.unimal.one.ui.viewmodel.RamaFilterState(
                publishedOnly = true,
                prodiCode = "TI",
                level = "S1",
                yearFromText = "2020",
                yearToText = "2025",
            ),
        )
        assertEquals("published", filters.status)
        assertEquals("TI", filters.prodiCode)
        assertEquals("S1", filters.qualificationLevel)
        assertEquals(2020, filters.yearFrom)
        assertNull(filters.status?.takeIf { it == "draft" })
    }

    @Test
    fun `portal transport report parses https available`() {
        val report = PortalTransportParser.parseReport(
            """{"status":"https_available","is_insecure_http":false,"warning":null}""",
        )
        assertEquals(PortalTransportKind.HTTPS, report.kind)
        assertFalse(report.isInsecureHttp)
        assertFalse(report.tlsFailure)
        assertNull(report.warning)
    }

    @Test
    fun `portal transport report parses http only with tls failure`() {
        val report = PortalTransportParser.parseReport(
            """{"status":{"http_only_available":{"tls_failure":true}},"is_insecure_http":true,"warning":"teks peringatan"}""",
        )
        assertEquals(PortalTransportKind.HTTP_ONLY, report.kind)
        assertTrue(report.tlsFailure)
        assertTrue(report.isInsecureHttp)
        assertEquals("teks peringatan", report.warning)
    }

    @Test
    fun `portal transport report unreachable and garbage stays honest`() {
        val unreachable = PortalTransportParser.parseReport(
            """{"status":"unreachable","is_insecure_http":false,"warning":null}""",
        )
        assertEquals(PortalTransportKind.UNREACHABLE, unreachable.kind)
        assertFalse(unreachable.isInsecureHttp)

        val garbage = PortalTransportParser.parseReport("bukan json sama sekali")
        assertEquals(PortalTransportKind.UNKNOWN, garbage.kind)
        assertFalse(garbage.isInsecureHttp)
    }

    @Test
    fun `portal sync summary parses counts and transport`() {
        val summary = PortalTransportParser.parseSummary(
            """{"snapshots_written":5,"grade_changes":2,"parser_mode":"verified_native","transport":{"status":"https_available","is_insecure_http":false,"warning":null}}""",
        )
        assertEquals(5, summary.snapshotsWritten)
        assertEquals(2, summary.gradeChanges)
        assertEquals("verified_native", summary.parserMode)
        assertEquals(PortalTransportKind.HTTPS, summary.transport.kind)
    }

    @Test
    fun `selector status reads new json format and legacy debug names`() {
        // Format kini: JSON serde snake_case ter-quote (ADR-0010).
        assertEquals(SelectorKind.VERIFIED, SelectorStatus.fromRaw("\"verified\""))
        assertEquals(SelectorKind.IMPORTED, SelectorStatus.fromRaw("\"user_imported\""))
        assertEquals(SelectorKind.UNVERIFIED, SelectorStatus.fromRaw("\"unverified_default\""))
        // Nama Debug legacy tetap diterima (toleransi mundur).
        assertEquals(SelectorKind.VERIFIED, SelectorStatus.fromRaw("Verified"))
        assertEquals(SelectorKind.IMPORTED, SelectorStatus.fromRaw("UserImported"))
        assertEquals(SelectorKind.UNVERIFIED, SelectorStatus.fromRaw("sampah"))
    }

    @Test
    fun `rama statistics parses engine json`() {
        val json = """
        {"records_live":12000,"records_tombstoned":3,"bookmarks":7,
         "attachments_total":900,"attachments_with_slot":850,"attachments_downloaded":120,
         "attachments_bytes":48000000,"departments":12,"subjects":300,
         "database_bytes":250000000,"pages_fetched_session":42,
         "records_total_indexed":11997,"last_sync_at_ms":1700000000000}
        """.trimIndent()
        val stats = SchedulePayloads.json.decodeFromString(RamaStatistics.serializer(), json)
        assertEquals(12000L, stats.recordsLive)
        assertEquals(7L, stats.bookmarks)
        assertEquals(120L, stats.attachmentsDownloaded)
        assertEquals(900L, stats.attachmentsTotal)
        assertEquals(250000000L, stats.databaseBytes)
        assertEquals(1700000000000L, stats.lastSyncAtMs)
    }
}
