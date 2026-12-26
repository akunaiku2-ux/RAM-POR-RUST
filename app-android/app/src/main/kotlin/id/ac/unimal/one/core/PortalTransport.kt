package id.ac.unimal.one.core

import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive

/** Klasifikasi transport Portal hasil probe engine. */
enum class PortalTransportKind { HTTPS, HTTP_ONLY, UNREACHABLE, UNKNOWN }

/** Laporan probe transport Portal (`PortalTransportReport` engine). */
data class PortalTransportReportUi(
    val kind: PortalTransportKind = PortalTransportKind.UNKNOWN,
    val tlsFailure: Boolean = false,
    val isInsecureHttp: Boolean = false,
    val warning: String? = null,
)

/** Ringkasan satu kali `portal_login_and_sync` + transport-nya. */
data class PortalSyncSummaryUi(
    val snapshotsWritten: Int = 0,
    val gradeChanges: Int = 0,
    val parserMode: String = "",
    val transport: PortalTransportReportUi = PortalTransportReportUi(),
)

/**
 * Parser murni JSON probe/login Portal. Enum serde externally-tagged:
 * `"https_available"`, `"unreachable"`, atau
 * `{"http_only_available":{"tls_failure":bool}}`. Kegagalan parse
 * menghasilkan nilai UNKNOWN yang jujur — tidak pernah HTTPS palsu.
 */
object PortalTransportParser {

    fun parseReport(jsonText: String): PortalTransportReportUi {
        val root = runCatching {
            SchedulePayloads.json.parseToJsonElement(jsonText).jsonObject
        }.getOrNull() ?: return PortalTransportReportUi()
        return reportFrom(root)
    }

    fun parseSummary(jsonText: String): PortalSyncSummaryUi {
        val root = runCatching {
            SchedulePayloads.json.parseToJsonElement(jsonText).jsonObject
        }.getOrNull() ?: return PortalSyncSummaryUi()
        return PortalSyncSummaryUi(
            snapshotsWritten = root.intField("snapshots_written"),
            gradeChanges = root.intField("grade_changes"),
            parserMode = root["parser_mode"]?.jsonPrimitive?.contentOrNull ?: "",
            transport = (root["transport"] as? JsonObject)?.let { reportFrom(it) }
                ?: PortalTransportReportUi(),
        )
    }

    private fun reportFrom(obj: JsonObject): PortalTransportReportUi {
        var kind = PortalTransportKind.UNKNOWN
        var tlsFailure = false
        when (val status = obj["status"]) {
            is JsonPrimitive -> kind = when (status.contentOrNull) {
                "https_available" -> PortalTransportKind.HTTPS
                "unreachable" -> PortalTransportKind.UNREACHABLE
                else -> PortalTransportKind.UNKNOWN
            }
            is JsonObject -> {
                if (status.containsKey("http_only_available")) {
                    kind = PortalTransportKind.HTTP_ONLY
                    val inner = status["http_only_available"] as? JsonObject
                    tlsFailure = inner?.get("tls_failure")?.jsonPrimitive?.booleanOrNull ?: false
                }
            }
            else -> Unit
        }
        return PortalTransportReportUi(
            kind = kind,
            tlsFailure = tlsFailure,
            isInsecureHttp = obj["is_insecure_http"]?.jsonPrimitive?.booleanOrNull
                ?: (kind == PortalTransportKind.HTTP_ONLY),
            warning = obj["warning"]?.jsonPrimitive?.contentOrNull,
        )
    }

    private fun JsonObject.intField(name: String): Int =
        this[name]?.jsonPrimitive?.contentOrNull?.toIntOrNull() ?: 0
}
