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

enum class GpaInputError { EMPTY_NAME, BAD_SKS, BAD_GRADE }

/** Reducer murni editor GPA -> DTO engine (dapat diuji tanpa Android). */
object GpaInput {
    fun rowsToCourses(rows: List<GpaRowUi>): Result<List<GpaCourse>, GpaInputError> {
        val out = mutableListOf<GpaCourse>()
        for (row in rows) {
            val name = row.name.trim()
            if (name.isEmpty()) return Result.failure(GpaInputErrorException(GpaInputError.EMPTY_NAME))
            val sks = row.sksText.trim().toLongOrNull()
                ?: return Result.failure(GpaInputErrorException(GpaInputError.BAD_SKS))
            if (sks !in 1..12) return Result.failure(GpaInputErrorException(GpaInputError.BAD_SKS))
            val grade = row.grade.trim().uppercase()
            if (grade !in GPA_GRADES) {
                return Result.failure(GpaInputErrorException(GpaInputError.BAD_GRADE))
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

class GpaInputErrorException(val error: GpaInputError) : Exception(error.name)
