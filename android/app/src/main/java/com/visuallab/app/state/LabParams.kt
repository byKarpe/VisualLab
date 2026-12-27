package com.visuallab.app.state

enum class NavSection(val label: String) {
    IMAGEN("Imagen"),
    PIXEL_ART("Píxel Art"),
    HUMO("Humo"),
    FUEGO("Fuego"),
    SALIDA("Salida")
}

enum class SmokeColorOption(val label: String, val rgb: FloatArray?) {
    RAINBOW("Arcoíris", null),
    WHITE("Blanco", floatArrayOf(0.92f, 0.95f, 1.00f)),
    CYAN("Cian", floatArrayOf(0.10f, 0.85f, 1.00f)),
    MAGENTA("Magenta", floatArrayOf(1.00f, 0.20f, 0.75f)),
    VIOLET("Violeta", floatArrayOf(0.62f, 0.30f, 1.00f)),
    ORANGE("Naranja", floatArrayOf(1.00f, 0.50f, 0.10f)),
    GREEN("Verde", floatArrayOf(0.25f, 1.00f, 0.55f))
}

enum class OutputResolution(val width: Int, val height: Int, val label: String) {
    HD(1280, 720, "1280×720"),
    FHD(1920, 1080, "1920×1080")
}

data class LabParams(
    val activeSection: NavSection = NavSection.IMAGEN,
    val imageName: String? = null,
    val hasImage: Boolean = false,
    val pixelSize: Int = 8,
    val colorLevels: Int = 8,
    val dither: Boolean = false,
    val hueCycle: Float = 0.00f,
    val smokeColor: SmokeColorOption = SmokeColorOption.RAINBOW,
    val brushSize: Int = 60,
    val smokeDensity: Float = 0.90f,
    val smokeDuration: Float = 1.0f,
    val fireIntensity: Float = 0.00f,
    val fireSpeed: Float = 1.00f,
    val firePalette: Int = 0,
    val outputResolution: OutputResolution = OutputResolution.HD,
    val ndiActive: Boolean = true
)
