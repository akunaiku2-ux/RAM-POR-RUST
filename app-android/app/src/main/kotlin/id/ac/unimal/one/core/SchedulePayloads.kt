package id.ac.unimal.one.core

import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.jsonPrimitive

/**
 * Parsing payload snapshot Portal. Payload KHS disimpan engine sebagai
 * tuple `(courses, ips)` -> JSON array `[courses, ips]`; jadwal/KRS berupa
 * array langsung. Kegagalan parse menghasilkan list kosong yang jujur
 * (UI menampilkan "belum ada data"), tidak pernah data karangan.
 */
/** Urutan hari untuk mengelompokkan jadwal (nilai `day` serde snake_case). */
val DAY_ORDER: List<String> = listOf("senin", "selasa", "rabu", "kamis", "jumat", "sabtu", "minggu")

object SchedulePayloads {
    val json: Json = Json {
        ignoreUnknownKeys = true
        coerceInputValues = true
    }

    fun schedules(snapshots: List<PortalSnapshot>): List<ScheduleEntry> =
        snapshots.filter { it.kind == "schedule" }
            .flatMap { snap ->
                runCatching {
                    json.decodeFromString<List<ScheduleEntry>>(snap.payloadJson)
                }.getOrDefault(emptyList())
            }

    fun krs(snapshots: List<PortalSnapshot>): List<KrsCourse> {
        val snap = snapshots.firstOrNull { it.kind == "krs" } ?: return emptyList()
        return runCatching {
            json.decodeFromString<List<KrsCourse>>(snap.payloadJson)
        }.getOrDefault(emptyList())
    }

    fun khs(snapshots: List<PortalSnapshot>): Pair<List<KhsCourse>, Double?> {
        val snap = snapshots.firstOrNull { it.kind == "khs" } ?: return emptyList<KhsCourse>() to null
        val parsed: Pair<List<KhsCourse>, Double?> = runCatching {
            val root = json.parseToJsonElement(snap.payloadJson)
            val array = root as? JsonArray ?: return emptyList<KhsCourse>() to null
            val courses: List<KhsCourse> = json.decodeFromJsonElement(
                kotlinx.serialization.builtins.ListSerializer(KhsCourse.serializer()),
                array[0],
            )
            val ips: Double? = array.getOrNull(1)?.jsonPrimitive?.let {
                runCatching { it.content.toDouble() }.getOrNull()
            }
            courses to ips
        }.getOrDefault(emptyList<KhsCourse>() to null)
        return parsed
    }

    fun transcript(snapshots: List<PortalSnapshot>): List<KhsCourse> {
        val snap = snapshots.firstOrNull { it.kind == "transcript" } ?: return emptyList()
        return runCatching {
            json.decodeFromString<List<KhsCourse>>(snap.payloadJson)
        }.getOrDefault(emptyList())
    }
}
