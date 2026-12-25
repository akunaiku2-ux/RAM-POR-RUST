package id.ac.unimal.one.core

import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.util.Locale

/** Format angka/waktu mengikuti locale UI (ID default). Angka dirender dengan `tnum` di UI. */
object Formatters {

    fun groupInt(value: Long, locale: Locale): String =
        String.format(locale, "%,d", value)

    fun formatGpa(value: Double, locale: Locale): String =
        String.format(locale, "%.2f", value)

    fun formatDecimal(value: Double, locale: Locale, digits: Int = 1): String =
        String.format(locale, "%%.%df", digits).let { String.format(locale, it, value) }

    fun formatBytes(bytes: Long, locale: Locale): String {
        val units = arrayOf("B", "KiB", "MiB", "GiB", "TiB")
        var value = bytes.toDouble()
        var unit = 0
        while (value >= 1024.0 && unit < units.lastIndex) {
            value /= 1024.0
            unit++
        }
        return if (unit == 0) {
            "${groupInt(bytes, locale)} ${units[unit]}"
        } else {
            "${formatDecimal(value, locale, 1)} ${units[unit]}"
        }
    }

    /** Menit sejak tengah malam -> "HH:MM" (WIB ditampilkan apa adanya dari engine). */
    fun formatMinutes(minute: Int): String {
        val normalized = ((minute % (24 * 60)) + 24 * 60) % (24 * 60)
        return String.format(Locale.US, "%02d:%02d", normalized / 60, normalized % 60)
    }

    fun formatEpochMs(ms: Long, locale: Locale, zone: ZoneId = ZoneId.of("Asia/Jakarta")): String {
        val formatter = DateTimeFormatter.ofPattern("yyyy-MM-dd HH:mm", locale)
        return Instant.ofEpochMilli(ms).atZone(zone).format(formatter)
    }
}
