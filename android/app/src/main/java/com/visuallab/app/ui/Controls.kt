package com.visuallab.app.ui

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.visuallab.app.ndi.NdiSenderService
import com.visuallab.app.ndi.NdiStatus
import com.visuallab.app.state.LabParams
import com.visuallab.app.state.OutputResolution
import com.visuallab.app.state.SmokeColorOption

@Composable
fun GlassCard(
    modifier: Modifier = Modifier,
    content: @Composable ColumnScope.() -> Unit
) {
    Box(
        modifier = modifier
            .clip(RoundedCornerShape(CardRadiusDp))
            .background(GlassFill)
            .border(1.dp, GlassBorder, RoundedCornerShape(CardRadiusDp))
            .padding(CardPaddingDp)
    ) {
        Column { content() }
    }
}

@Composable
fun PillButton(
    text: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    active: Boolean = false
) {
    val bg = if (active) PrimaryGradient else Brush.linearGradient(listOf(PillFill, PillFill))
    val borderCol = if (active) Color(0x45FFFFFF) else Color(0x1FFFFFFF)

    Box(
        modifier = modifier
            .clip(RoundedCornerShape(255.dp))
            .background(bg)
            .border(1.dp, borderCol, RoundedCornerShape(255.dp))
            .clickable { onClick() }
            .padding(horizontal = 14.dp, vertical = 6.dp),
        contentAlignment = Alignment.Center
    ) {
        Text(
            text = text,
            style = VisualLabTypography.Body.copy(fontSize = 13.sp, color = TextMain)
        )
    }
}

@Composable
fun PrimaryActionButton(
    text: String,
    onClick: () -> Unit,
    modifier: Modifier = Modifier
) {
    Box(
        modifier = modifier
            .shadow(elevation = 6.dp, shape = RoundedCornerShape(255.dp), spotColor = AccentOrange)
            .clip(RoundedCornerShape(255.dp))
            .background(PrimaryGradient)
            .border(1.dp, Color(0x45FFFFFF), RoundedCornerShape(255.dp))
            .clickable { onClick() }
            .padding(horizontal = 16.dp, vertical = 8.dp),
        contentAlignment = Alignment.Center
    ) {
        Text(
            text = text,
            style = VisualLabTypography.Body.copy(fontSize = 13.sp, color = TextMain)
        )
    }
}

@Composable
fun LabSlider(
    label: String,
    value: Float,
    onValueChange: (Float) -> Unit,
    valueRange: ClosedFloatingPointRange<Float>,
    steps: Int = 0,
    displayValue: String
) {
    Column(modifier = Modifier.fillMaxWidth().padding(vertical = 4.dp)) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween
        ) {
            Text(text = label, style = VisualLabTypography.Label)
            Text(text = displayValue, style = VisualLabTypography.Label.copy(color = TextMain))
        }
        Slider(
            value = value,
            onValueChange = onValueChange,
            valueRange = valueRange,
            steps = steps,
            colors = SliderDefaults.colors(
                thumbColor = AccentOrange,
                activeTrackColor = AccentOrange,
                inactiveTrackColor = Color(0x33FFFFFF)
            )
        )
    }
}

@Composable
fun SectionHeader(title: String) {
    Text(
        text = title.uppercase(),
        style = VisualLabTypography.SectionHeader,
        modifier = Modifier.padding(bottom = 8.dp)
    )
}

// ---------- SECTION CONTROLS ----------

@Composable
fun ImagenControls(
    params: LabParams,
    onPickImage: () -> Unit,
    onRemoveImage: () -> Unit
) {
    Column(verticalArrangement = Arrangement.spacedBy(16.dp)) {
        GlassCard(modifier = Modifier.fillMaxWidth()) {
            SectionHeader("Imagen de Entrada")
            Text(
                text = params.imageName ?: "Sin imagen: se muestra el fondo continuo de Visual Lab.",
                style = VisualLabTypography.Body,
                modifier = Modifier.padding(bottom = 12.dp)
            )
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                PrimaryActionButton(
                    text = "Cargar imagen…",
                    onClick = onPickImage
                )
                if (params.hasImage) {
                    PillButton(
                        text = "Quitar imagen",
                        onClick = onRemoveImage
                    )
                }
            }
            Spacer(modifier = Modifier.height(10.dp))
            Text(
                text = "Formatos: PNG, JPG, WebP y BMP.",
                style = VisualLabTypography.Caption
            )
        }

        GlassCard(modifier = Modifier.fillMaxWidth()) {
            SectionHeader("Cómo se usa")
            val steps = listOf(
                "1. Carga una imagen para convertirla en pixel art.",
                "2. Ajusta píxel, colores y trama en Píxel Art.",
                "3. Pinta humo con el dedo en la vista previa.",
                "4. Añade fuego si quieres y elige la resolución.",
                "5. En Resolume, elige la fuente NDI «Visual Lab (Android)»."
            )
            steps.forEach { step ->
                Text(
                    text = step,
                    style = VisualLabTypography.Body.copy(color = TextDim),
                    modifier = Modifier.padding(vertical = 2.dp)
                )
            }
        }
    }
}

@Composable
fun PixelArtControls(
    params: LabParams,
    onParamsChange: (LabParams) -> Unit
) {
    Column(verticalArrangement = Arrangement.spacedBy(16.dp)) {
        if (!params.hasImage) {
            GlassCard(modifier = Modifier.fillMaxWidth()) {
                Text(
                    text = "Carga una imagen en la pestaña Imagen para activar el pixel art.",
                    style = VisualLabTypography.Body.copy(color = TextDim)
                )
            }
        }

        GlassCard(modifier = Modifier.fillMaxWidth()) {
            SectionHeader("Ajustes de Pixel Art")

            LabSlider(
                label = "Píxel",
                value = params.pixelSize.toFloat(),
                onValueChange = { onParamsChange(params.copy(pixelSize = it.toInt())) },
                valueRange = 1f..32f,
                steps = 30,
                displayValue = "${params.pixelSize} px"
            )

            LabSlider(
                label = "Colores",
                value = params.colorLevels.toFloat(),
                onValueChange = { onParamsChange(params.copy(colorLevels = it.toInt())) },
                valueRange = 2f..16f,
                steps = 13,
                displayValue = "${params.colorLevels} niveles"
            )

            LabSlider(
                label = "Ciclo de color",
                value = params.hueCycle,
                onValueChange = { onParamsChange(params.copy(hueCycle = it)) },
                valueRange = 0f..1f,
                displayValue = String.format("%.2f", params.hueCycle)
            )

            Row(
                verticalAlignment = Alignment.CenterVertically,
                modifier = Modifier.padding(vertical = 4.dp)
            ) {
                Checkbox(
                    checked = params.dither,
                    onCheckedChange = { onParamsChange(params.copy(dither = it)) },
                    colors = CheckboxDefaults.colors(checkedColor = AccentOrange)
                )
                Text(
                    text = "Trama Bayer (dither)",
                    style = VisualLabTypography.Body,
                    modifier = Modifier.padding(start = 6.dp)
                )
            }

            Text(
                text = "Píxel = tamaño de cada bloque en píxeles de salida. Colores = niveles por canal.",
                style = VisualLabTypography.Caption,
                modifier = Modifier.padding(top = 4.dp)
            )
        }

        GlassCard(modifier = Modifier.fillMaxWidth()) {
            SectionHeader("Vista Rápida")
            val ditherText = if (params.dither) " · trama activa" else ""
            Text(
                text = "Bloque de ${params.pixelSize} px · ${params.colorLevels} niveles$ditherText",
                style = VisualLabTypography.Body.copy(color = AccentOrange)
            )
        }
    }
}

@Composable
fun HumoControls(
    params: LabParams,
    onParamsChange: (LabParams) -> Unit,
    onClearFluid: () -> Unit
) {
    Column(verticalArrangement = Arrangement.spacedBy(16.dp)) {
        GlassCard(modifier = Modifier.fillMaxWidth()) {
            SectionHeader("Color del Humo")
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                SmokeColorOption.entries.forEach { option ->
                    val isSelected = params.smokeColor == option
                    Column(
                        horizontalAlignment = Alignment.CenterHorizontally,
                        modifier = Modifier.clickable { onParamsChange(params.copy(smokeColor = option)) }
                    ) {
                        Box(
                            modifier = Modifier
                                .size(32.dp)
                                .border(
                                    width = if (isSelected) 2.dp else 0.dp,
                                    color = if (isSelected) AccentOrange else Color.Transparent,
                                    shape = CircleShape
                                )
                                .padding(3.dp)
                                .clip(CircleShape),
                            contentAlignment = Alignment.Center
                        ) {
                            if (option == SmokeColorOption.RAINBOW) {
                                Canvas(modifier = Modifier.fillMaxSize()) {
                                    drawCircle(
                                        brush = Brush.sweepGradient(
                                            listOf(
                                                Color.Red, Color.Yellow, Color.Green,
                                                Color.Cyan, Color.Blue, Color.Magenta, Color.Red
                                            )
                                        )
                                    )
                                }
                            } else {
                                val rgb = option.rgb ?: floatArrayOf(1f, 1f, 1f)
                                Box(
                                    modifier = Modifier
                                        .fillMaxSize()
                                        .background(Color(rgb[0], rgb[1], rgb[2]))
                                )
                            }
                        }
                        Spacer(modifier = Modifier.height(4.dp))
                        Text(
                            text = option.label,
                            style = VisualLabTypography.Micro.copy(
                                color = if (isSelected) TextMain else TextFaint
                            )
                        )
                    }
                }
            }
            Spacer(modifier = Modifier.height(8.dp))
            Text(
                text = "Activo: ${params.smokeColor.label}",
                style = VisualLabTypography.Label.copy(color = AccentOrange)
            )
        }

        GlassCard(modifier = Modifier.fillMaxWidth()) {
            SectionHeader("Pincel")

            LabSlider(
                label = "Tamaño",
                value = params.brushSize.toFloat(),
                onValueChange = { onParamsChange(params.copy(brushSize = it.toInt())) },
                valueRange = 8f..120f,
                steps = 111,
                displayValue = "${params.brushSize}"
            )

            LabSlider(
                label = "Densidad",
                value = params.smokeDensity,
                onValueChange = { onParamsChange(params.copy(smokeDensity = it)) },
                valueRange = 0.20f..1.50f,
                displayValue = String.format("%.2f", params.smokeDensity)
            )

            LabSlider(
                label = "Duración (s)",
                value = params.smokeDuration,
                onValueChange = { onParamsChange(params.copy(smokeDuration = it)) },
                valueRange = 0.4f..4.0f,
                displayValue = String.format("%.1f s", params.smokeDuration)
            )

            PillButton(
                text = "Limpiar humo",
                onClick = onClearFluid,
                modifier = Modifier.padding(top = 8.dp)
            )

            Text(
                text = "Arrastra sobre la vista previa: el fluido sigue el movimiento y se arremolina como en WebGL-Fluid-Simulation.",
                style = VisualLabTypography.Caption,
                modifier = Modifier.padding(top = 10.dp)
            )
        }
    }
}

@Composable
fun FuegoControls(
    params: LabParams,
    onParamsChange: (LabParams) -> Unit
) {
    Column(verticalArrangement = Arrangement.spacedBy(16.dp)) {
        GlassCard(modifier = Modifier.fillMaxWidth()) {
            SectionHeader("Fuego Procedural")

            LabSlider(
                label = "Intensidad",
                value = params.fireIntensity,
                onValueChange = { onParamsChange(params.copy(fireIntensity = it)) },
                valueRange = 0.00f..1.00f,
                displayValue = String.format("%.2f", params.fireIntensity)
            )

            LabSlider(
                label = "Velocidad",
                value = params.fireSpeed,
                onValueChange = { onParamsChange(params.copy(fireSpeed = it)) },
                valueRange = 0.20f..3.00f,
                displayValue = String.format("%.2f", params.fireSpeed)
            )

            Text(
                text = "PALETA",
                style = VisualLabTypography.Label,
                modifier = Modifier.padding(top = 8.dp, bottom = 6.dp)
            )

            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                listOf("Clásico", "Verde", "Azul").forEachIndexed { index, name ->
                    PillButton(
                        text = name,
                        onClick = { onParamsChange(params.copy(firePalette = index)) },
                        active = params.firePalette == index
                    )
                }
            }

            Text(
                text = "El fuego sube desde el borde inferior y se suma sobre el pixel art o el fondo.",
                style = VisualLabTypography.Caption,
                modifier = Modifier.padding(top = 12.dp)
            )
        }
    }
}

@Composable
fun SalidaControls(
    params: LabParams,
    senderService: NdiSenderService?,
    onParamsChange: (LabParams) -> Unit
) {
    Column(verticalArrangement = Arrangement.spacedBy(16.dp)) {
        GlassCard(modifier = Modifier.fillMaxWidth()) {
            SectionHeader("Resolución de Salida")
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                OutputResolution.entries.forEach { res ->
                    PillButton(
                        text = res.label,
                        onClick = { onParamsChange(params.copy(outputResolution = res)) },
                        active = params.outputResolution == res
                    )
                }
            }
            Text(
                text = "Salida constante a 30 fps.",
                style = VisualLabTypography.Caption,
                modifier = Modifier.padding(top = 8.dp)
            )
        }

        GlassCard(modifier = Modifier.fillMaxWidth()) {
            SectionHeader("Salida NDI")

            val status = senderService?.status ?: NdiStatus.Disabled
            val (statusText, statusColor) = when (status) {
                is NdiStatus.Running -> {
                    val count = status.connections
                    val suffix = if (count == 1) "1 receptor" else "$count receptores"
                    Pair("NDI: emitiendo · Visual Lab (Android) · $suffix", StatusGreen)
                }
                is NdiStatus.Starting -> Pair("NDI: iniciando…", StatusYellow)
                is NdiStatus.Stopped -> Pair("NDI: detenido", TextFaint)
                is NdiStatus.Disabled -> Pair("NDI: no disponible · SDK NDI de Android no incluido", StatusRedSoft)
                is NdiStatus.Error -> Pair("NDI: no disponible · ${status.message}", StatusRedSoft)
            }

            Row(
                verticalAlignment = Alignment.CenterVertically,
                modifier = Modifier.padding(bottom = 12.dp)
            ) {
                Box(
                    modifier = Modifier
                        .size(8.dp)
                        .clip(CircleShape)
                        .background(statusColor)
                )
                Spacer(modifier = Modifier.width(8.dp))
                Text(text = statusText, style = VisualLabTypography.Label.copy(color = TextMain))
            }

            val isRunning = status is NdiStatus.Running || status is NdiStatus.Starting
            PrimaryActionButton(
                text = if (isRunning) "Detener NDI" else "Iniciar NDI",
                onClick = {
                    if (isRunning) {
                        senderService?.stop()
                        onParamsChange(params.copy(ndiActive = false))
                    } else {
                        senderService?.start()
                        onParamsChange(params.copy(ndiActive = true))
                    }
                }
            )

            Text(
                text = "En Resolume Arena abre una fuente NDI y elige «Visual Lab (Android)». El dispositivo tiene que estar en la misma red que el equipo con Resolume.",
                style = VisualLabTypography.Caption,
                modifier = Modifier.padding(top = 12.dp)
            )
        }
    }
}
