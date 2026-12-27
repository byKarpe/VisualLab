package com.visuallab.app.ui

import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

val BackdropTop = Color(0xFF160B2E)
val BackdropMid = Color(0xFF221044)
val BackdropBottom = Color(0xFF2B1456)

val Halo1Color = Color(0x546A1B9A) // 33% alpha (84/255)
val Halo2Color = Color(0x45A8249A) // 27% alpha (70/255)

val GlassFill = Color(0x12FFFFFF)        // 7%
val GlassFillHover = Color(0x1CFFFFFF)   // 11%
val GlassBorder = Color(0x24FFFFFF)      // 14%
val PillFill = Color(0x29FFFFFF)         // 16%

val AccentStart = Color(0xFFD926AA)
val AccentEnd = Color(0xFF7C2AE8)
val AccentOrange = Color(0xFFC04BFF)     // ORANGE / glow accent
val AccentSoft = Color(0x2DC04BFF)       // 18%

val StatusGreen = Color(0xFF28C840)
val StatusYellow = Color(0xFFFEBC2E)
val StatusRedSoft = Color(0xFFFF8282)

val TextMain = Color(0xFFFFFFFF)
val TextDim = Color(0xFFC8BFE0)
val TextFaint = Color(0xFF9085B0)

val ActiveRailBg = Color(0x787C2AE8)     // #7C2AE8 @ 47%
val ActiveRailBorder = Color(0xAAC04BFF) // #C04BFF @ 67%
val ActiveRailGlow = Color(0x24C04BFF)   // #C04BFF @ 14%

val CardRadiusDp = 16.dp
val CardPaddingDp = 18.dp
val TitlebarHeightDp = 44.dp
val SidebarWidthDp = 68.dp

val PrimaryGradient = Brush.horizontalGradient(
    colors = listOf(AccentStart, AccentEnd)
)

object VisualLabTypography {
    val Display = TextStyle(
        fontFamily = FontFamily.Default,
        fontWeight = FontWeight.Bold,
        fontSize = 19.sp,
        color = TextMain
    )
    val Title = TextStyle(
        fontFamily = FontFamily.Default,
        fontWeight = FontWeight.SemiBold,
        fontSize = 15.sp,
        color = TextMain
    )
    val SectionHeader = TextStyle(
        fontFamily = FontFamily.Default,
        fontWeight = FontWeight.Bold,
        fontSize = 10.5.sp,
        color = TextFaint
    )
    val Body = TextStyle(
        fontFamily = FontFamily.Default,
        fontWeight = FontWeight.Normal,
        fontSize = 13.sp,
        color = TextMain
    )
    val Label = TextStyle(
        fontFamily = FontFamily.Default,
        fontWeight = FontWeight.Medium,
        fontSize = 11.sp,
        color = TextDim
    )
    val Caption = TextStyle(
        fontFamily = FontFamily.Default,
        fontWeight = FontWeight.Normal,
        fontSize = 9.5.sp,
        color = TextFaint
    )
    val Micro = TextStyle(
        fontFamily = FontFamily.Default,
        fontWeight = FontWeight.Normal,
        fontSize = 8.5.sp,
        color = TextFaint
    )
}

private val DarkColorScheme = darkColorScheme(
    primary = AccentOrange,
    secondary = AccentEnd,
    background = BackdropTop,
    surface = GlassFill,
    onPrimary = TextMain,
    onBackground = TextMain,
    onSurface = TextMain
)

@Composable
fun VisualLabTheme(content: @Composable () -> Unit) {
    MaterialTheme(
        colorScheme = DarkColorScheme,
        typography = Typography(
            bodyLarge = VisualLabTypography.Body,
            titleMedium = VisualLabTypography.Title,
            labelSmall = VisualLabTypography.Label
        ),
        content = content
    )
}
