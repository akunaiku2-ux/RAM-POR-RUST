package id.ac.unimal.one.ui.theme

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.dynamicDarkColorScheme
import androidx.compose.material3.dynamicLightColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp
import android.os.Build

/**
 * Tema Unimal One — token sama dengan `docs/design-system.md` & Windows palette.
 * Mode: system | light | dark | amoled. Dynamic color (Monet) adalah opt-in
 * pengguna (API 31+); default tetap hijau akademik Unimal.
 */
private val LightColors = lightColorScheme(
    primary = Color(0xFF145C3E),
    onPrimary = Color.White,
    primaryContainer = Color(0xFFCBEED9),
    onPrimaryContainer = Color(0xFF0F4730),
    secondary = Color(0xFF0A5FA8),
    onSecondary = Color.White,
    tertiary = Color(0xFF945800),
    onTertiary = Color.White,
    error = Color(0xFFBA1A1A),
    onError = Color.White,
    surface = Color(0xFFF7F9F7),
    onSurface = Color(0xFF181D1A),
    onSurfaceVariant = Color(0xFF434E47),
    surfaceContainerLowest = Color.White,
    surfaceContainerLow = Color(0xFFF0F4F1),
    surfaceContainer = Color(0xFFE9EFEA),
    surfaceContainerHigh = Color(0xFFE2EAE3),
    surfaceContainerHighest = Color(0xFFDCE5DD),
    outline = Color(0xFF7A857D),
    outlineVariant = Color(0xFFC2CCC4),
)

private val DarkColors = darkColorScheme(
    primary = Color(0xFF86D9AF),
    onPrimary = Color(0xFF06301D),
    primaryContainer = Color(0xFF0F4730),
    onPrimaryContainer = Color(0xFFCBEED9),
    secondary = Color(0xFF80BEFF),
    onSecondary = Color(0xFF00315E),
    tertiary = Color(0xFFFFC166),
    onTertiary = Color(0xFF4A2E00),
    error = Color(0xFFFFB4AB),
    onError = Color(0xFF690005),
    surface = Color(0xFF0E1310),
    onSurface = Color(0xFFE1E7E3),
    onSurfaceVariant = Color(0xFFB9C4BC),
    surfaceContainerLowest = Color(0xFF151B17),
    surfaceContainerLow = Color(0xFF19201B),
    surfaceContainer = Color(0xFF19201B),
    surfaceContainerHigh = Color(0xFF232B25),
    surfaceContainerHighest = Color(0xFF2D362F),
    outline = Color(0xFF8A968D),
    outlineVariant = Color(0xFF434E47),
)

private val AmoledColors = darkColorScheme(
    primary = Color(0xFF86D9AF),
    onPrimary = Color(0xFF06301D),
    primaryContainer = Color(0xFF0F4730),
    onPrimaryContainer = Color(0xFFCBEED9),
    secondary = Color(0xFF80BEFF),
    onSecondary = Color(0xFF00315E),
    tertiary = Color(0xFFFFC166),
    onTertiary = Color(0xFF4A2E00),
    error = Color(0xFFFFB4AB),
    onError = Color(0xFF690005),
    surface = Color.Black,
    onSurface = Color(0xFFE1E7E3),
    onSurfaceVariant = Color(0xFFB9C4BC),
    surfaceContainerLowest = Color.Black,
    surfaceContainerLow = Color(0xFF0B0F0C),
    surfaceContainer = Color(0xFF111613),
    surfaceContainerHigh = Color(0xFF171D19),
    surfaceContainerHighest = Color(0xFF1E2621),
    outline = Color(0xFF8A968D),
    outlineVariant = Color(0xFF434E47),
)

private val UnimalTypography = Typography(
    headlineMedium = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontWeight = FontWeight.SemiBold,
        fontSize = 28.sp,
        lineHeight = 34.sp,
    ),
    titleLarge = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontWeight = FontWeight.SemiBold,
        fontSize = 22.sp,
        lineHeight = 28.sp,
    ),
    titleMedium = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontWeight = FontWeight.Medium,
        fontSize = 16.sp,
        lineHeight = 24.sp,
    ),
    bodyLarge = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontSize = 16.sp,
        lineHeight = 24.sp,
    ),
    bodyMedium = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontSize = 14.sp,
        lineHeight = 20.sp,
    ),
    labelLarge = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontWeight = FontWeight.Medium,
        fontSize = 14.sp,
        lineHeight = 20.sp,
    ),
    labelSmall = TextStyle(
        fontFamily = FontFamily.SansSerif,
        fontWeight = FontWeight.Medium,
        fontSize = 11.sp,
        lineHeight = 16.sp,
    ),
)

/** Gaya angka tabular (`tnum`) untuk jam, SKS, IPK, tahun, ukuran (UI-HC-13). */
val tabularTextStyle = TextStyle(fontFeatureSettings = "tnum")

@Composable
fun UnimalTheme(
    themeMode: String,
    dynamicColor: Boolean,
    content: @Composable () -> Unit,
) {
    val context = LocalContext.current
    val systemDark = isSystemInDarkTheme()
    val useDark = when (themeMode) {
        "dark", "amoled" -> true
        "light" -> false
        else -> systemDark
    }
    val colorScheme = when {
        dynamicColor && Build.VERSION.SDK_INT >= Build.VERSION_CODES.S -> {
            if (useDark) dynamicDarkColorScheme(context) else dynamicLightColorScheme(context)
        }
        themeMode == "amoled" -> AmoledColors
        useDark -> DarkColors
        else -> LightColors
    }
    // MotionScheme.expressive() (M3E) dipakai MaterialTheme bawaan 1.5.0;
    // indikator wavy dirujuk langsung dari material3 di komponen.
    MaterialTheme(
        colorScheme = colorScheme,
        typography = UnimalTypography,
        content = content,
    )
}
