package id.ac.unimal.one.core

/** Huruf nilai yang diakui kalkulator (selaras unimal-academic GradeLetter). */
val GPA_GRADES: List<String> = listOf("A", "A-", "B+", "B", "B-", "C+", "C", "D", "E")

/** Preset skala untuk FFI (`indonesia_default` | `plus_minus_370` | `custom`). */
val GPA_PRESETS: List<String> = listOf("indonesia_default", "plus_minus_370", "custom")

/** Kebijakan retake untuk FFI (`best_grade` | `last_grade` | `all_attempts`). */
val GPA_POLICIES: List<String> = listOf("best_grade", "last_grade", "all_attempts")

/** Satu baris editor GPA (teks mentah pengguna). */
data class GpaRowUi(
    val name: String = "",
    val code: String = "",
    val sksText: String = "3",
    val grade: String = "A",
    val retake: Boolean = false,
)

/** Galat validasi input GPA (dipetakan UI ke pesan terjemahan per baris). */
sealed class GpaInputError {
    data class SksOutOfRange(val rowIndex: Int, val value: String) : GpaInputError()
    data class GradeRequired(val rowIndex: Int) : GpaInputError()
    data class NameRequired(val rowIndex: Int) : GpaInputError()
    data object NoCourses : GpaInputError()
    data object CoursesTooMany : GpaInputError()
}

/** Reducer murni editor GPA -> DTO engine (dapat diuji tanpa Android). */
object GpaInput {
    private const val MAX_COURSES = 100

    fun rowsToCourses(rows: List<GpaRowUi>): Result<List<GpaCourse>> {
        if (rows.isEmpty()) {
            return Result.failure(GpaInputErrorException(GpaInputError.NoCourses))
        }
        if (rows.size > MAX_COURSES) {
            return Result.failure(GpaInputErrorException(GpaInputError.CoursesTooMany))
        }
        val out = mutableListOf<GpaCourse>()
        for ((index, row) in rows.withIndex()) {
            val name = row.name.trim()
            if (name.isEmpty()) {
                return Result.failure(GpaInputErrorException(GpaInputError.NameRequired(index)))
            }
            val sksText = row.sksText.trim()
            val sks = sksText.toLongOrNull()
            if (sks == null || sks !in 1..12) {
                return Result.failure(
                    GpaInputErrorException(GpaInputError.SksOutOfRange(index, sksText)),
                )
            }
            val grade = row.grade.trim().uppercase()
            if (grade !in GPA_GRADES) {
                return Result.failure(GpaInputErrorException(GpaInputError.GradeRequired(index)))
            }
            out += GpaCourse(
                name = name,
                code = row.code.trim().ifEmpty { null },
                sks = sks,
                gradeLetter = grade,
                isRetake = row.retake,
            )
        }
        return Result.success(out)
    }
}

class GpaInputErrorException(val error: GpaInputError) : Exception(
    error::class.simpleName ?: "GpaInputError",
)
