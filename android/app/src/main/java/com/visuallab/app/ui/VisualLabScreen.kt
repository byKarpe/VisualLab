package com.visuallab.app.ui

import android.opengl.GLSurfaceView
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawWithCache
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.viewinterop.AndroidView
import com.visuallab.app.ndi.NdiSenderService
import com.visuallab.app.ndi.NdiStatus
import com.visuallab.app.render.GlRenderer
import com.visuallab.app.state.LabParams
import com.visuallab.app.state.NavSection

@Composable
fun VisualLabApp(
    params: LabParams,
    onParamsChange: (LabParams) -> Unit,
    senderService: NdiSenderService?,
    renderer: GlRenderer,
    onPickImage: () -> Unit,
    onRemoveImage: () -> Unit
) {
    Box(
        modifier = Modifier
            .fillMaxSize()
            .drawWithCache {
                val w = size.width
                val h = size.height
                val minDim = minOf(w, h)

                val vertBrush = Brush.verticalGradient(
                    colors = listOf(BackdropTop, BackdropMid, BackdropBottom)
                )
                val halo1Brush = Brush.radialGradient(
                    colors = listOf(Halo1Color, Color.Transparent),
                    center = Offset(w * 0.62f, h * 0.40f),
                    radius = minDim * 0.55f
                )
                val halo2Brush = Brush.radialGradient(
                    colors = listOf(Halo2Color, Color.Transparent),
                    center = Offset(w * 0.24f, h * 0.72f),
                    radius = minDim * 0.46f
                )

                onDrawBehind {
                    drawRect(vertBrush)
                    drawRect(halo1Brush)
                    drawRect(halo2Brush)
                }
            }
            .padding(6.dp)
            .border(1.dp, GlassBorder, RoundedCornerShape(16.dp))
            .padding(8.dp)
    ) {
        Column(modifier = Modifier.fillMaxSize()) {
            TopBar(senderService = senderService)

            Row(
                modifier = Modifier
                    .weight(1f)
                    .fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(12.dp)
            ) {
                SidebarRail(
                    activeSection = params.activeSection,
                    onSectionSelect = { onParamsChange(params.copy(activeSection = it)) }
                )

                Column(
                    modifier = Modifier
                        .weight(1f)
                        .fillMaxHeight(),
                    verticalArrangement = Arrangement.Center,
                    horizontalAlignment = Alignment.CenterHorizontally
                ) {
                    Box(
                        modifier = Modifier
                            .fillMaxWidth()
                            .aspectRatio(16f / 9f)
                            .clip(RoundedCornerShape(12.dp))
                            .border(1.dp, GlassBorder, RoundedCornerShape(12.dp))
                    ) {
                        AndroidView(
                            factory = { ctx ->
                                GLSurfaceView(ctx).apply {
                                    setEGLContextClientVersion(3)
                                    setEGLConfigChooser(8, 8, 8, 8, 0, 0)
                                    preserveEGLContextOnPause = true
                                    setRenderer(renderer)
                                    renderMode = GLSurfaceView.RENDERMODE_CONTINUOUSLY
                                    setOnTouchListener { _, event ->
                                        renderer.onTouch(event)
                                        true
                                    }
                                }
                            },
                            modifier = Modifier.fillMaxSize()
                        )
                    }

                    Spacer(modifier = Modifier.height(6.dp))

                    val helperText = when {
                        params.activeSection == NavSection.HUMO -> "Arrastra sobre la vista previa para pintar humo"
                        params.activeSection == NavSection.IMAGEN && !params.hasImage -> "Carga una imagen para empezar"
                        else -> "La vista previa muestra exactamente lo que sale por NDI"
                    }
                    Text(
                        text = helperText,
                        style = VisualLabTypography.Caption
                    )
                }

                Box(
                    modifier = Modifier
                        .width(328.dp)
                        .fillMaxHeight()
                        .verticalScroll(rememberScrollState())
                ) {
                    when (params.activeSection) {
                        NavSection.IMAGEN -> ImagenControls(
                            params = params,
                            onPickImage = onPickImage,
                            onRemoveImage = onRemoveImage
                        )
                        NavSection.PIXEL_ART -> PixelArtControls(
                            params = params,
                            onParamsChange = onParamsChange
                        )
                        NavSection.HUMO -> HumoControls(
                            params = params,
                            onParamsChange = onParamsChange,
                            onClearFluid = { renderer.clearFluid() }
                        )
                        NavSection.FUEGO -> FuegoControls(
                            params = params,
                            onParamsChange = onParamsChange
                        )
                        NavSection.SALIDA -> SalidaControls(
                            params = params,
                            senderService = senderService,
                            onParamsChange = onParamsChange
                        )
                    }
                }
            }

            BottomStatusBar(
                params = params,
                senderService = senderService
            )
        }
    }
}

@Composable
fun TopBar(senderService: NdiSenderService?) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .height(TitlebarHeightDp)
            .padding(horizontal = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween
    ) {
        Spacer(modifier = Modifier.width(100.dp))

        Text(
            text = "Visual Lab",
            style = VisualLabTypography.Label.copy(
                fontSize = 12.5.sp,
                color = TextDim
            )
        )

        Row(verticalAlignment = Alignment.CenterVertically) {
            val status = senderService?.status ?: NdiStatus.Disabled
            val (text, color) = when (status) {
                is NdiStatus.Running -> Pair("NDI: emitiendo", StatusGreen)
                is NdiStatus.Starting -> Pair("NDI: iniciando", StatusYellow)
                is NdiStatus.Stopped -> Pair("NDI: detenido", TextFaint)
                else -> Pair("NDI: no disponible", StatusRedSoft)
            }
            Box(
                modifier = Modifier
                    .size(6.dp)
                    .clip(CircleShape)
                    .background(color)
            )
            Spacer(modifier = Modifier.width(6.dp))
            Text(
                text = text,
                style = VisualLabTypography.Label.copy(fontSize = 11.sp, color = TextDim)
            )
        }
    }
}

@Composable
fun SidebarRail(
    activeSection: NavSection,
    onSectionSelect: (NavSection) -> Unit
) {
    Column(
        modifier = Modifier
            .width(SidebarWidthDp)
            .fillMaxHeight(),
        verticalArrangement = Arrangement.spacedBy(6.dp),
        horizontalAlignment = Alignment.CenterHorizontally
    ) {
        val items = listOf(
            NavSection.IMAGEN to LabIcons.Image,
            NavSection.PIXEL_ART to LabIcons.GridOn,
            NavSection.HUMO to LabIcons.Smoke,
            NavSection.FUEGO to LabIcons.Fire,
            NavSection.SALIDA to LabIcons.Cast
        )

        items.forEach { (section, icon) ->
            val isActive = activeSection == section
            SidebarItem(
                label = section.label,
                icon = icon,
                isActive = isActive,
                onClick = { onSectionSelect(section) }
            )
        }
    }
}

@Composable
fun SidebarItem(
    label: String,
    icon: ImageVector,
    isActive: Boolean,
    onClick: () -> Unit
) {
    Box(
        modifier = Modifier
            .size(width = 52.dp, height = 54.dp)
            .then(
                if (isActive) {
                    Modifier
                        .shadow(elevation = 5.dp, shape = RoundedCornerShape(14.dp), spotColor = AccentOrange)
                        .clip(RoundedCornerShape(14.dp))
                        .background(ActiveRailBg)
                        .border(1.dp, ActiveRailBorder, RoundedCornerShape(14.dp))
                } else {
                    Modifier
                        .clip(RoundedCornerShape(14.dp))
                        .background(GlassFill)
                        .clickable { onClick() }
                }
            ),
        contentAlignment = Alignment.Center
    ) {
        if (isActive) {
            Box(
                modifier = Modifier
                    .align(Alignment.CenterStart)
                    .padding(start = 2.dp)
                    .size(width = 3.dp, height = 18.dp)
                    .clip(RoundedCornerShape(4.dp))
                    .background(AccentOrange)
            )
        }

        Column(
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.Center
        ) {
            Icon(
                imageVector = icon,
                contentDescription = label,
                tint = if (isActive) TextMain else TextDim,
                modifier = Modifier.size(20.dp)
            )
            Spacer(modifier = Modifier.height(2.dp))
            Text(
                text = label,
                style = VisualLabTypography.Micro.copy(
                    color = if (isActive) TextMain else TextFaint
                )
            )
        }
    }
}

@Composable
fun BottomStatusBar(
    params: LabParams,
    senderService: NdiSenderService?
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .height(26.dp)
            .padding(horizontal = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween
    ) {
        val status = senderService?.status ?: NdiStatus.Disabled
        val (statusText, statusColor) = when (status) {
            is NdiStatus.Running -> {
                val conns = status.connections
                val suffix = if (conns == 1) "1 receptor" else "$conns receptores"
                Pair("NDI: emitiendo · Visual Lab (Android) · $suffix", StatusGreen)
            }
            is NdiStatus.Starting -> Pair("NDI: iniciando…", StatusYellow)
            is NdiStatus.Stopped -> Pair("NDI: detenido", TextFaint)
            else -> Pair("NDI: no disponible", StatusRedSoft)
        }

        Row(verticalAlignment = Alignment.CenterVertically) {
            Box(
                modifier = Modifier
                    .size(6.dp)
                    .clip(CircleShape)
                    .background(statusColor)
            )
            Spacer(modifier = Modifier.width(6.dp))
            Text(
                text = statusText,
                style = VisualLabTypography.Label.copy(fontSize = 11.sp, color = TextDim)
            )
        }

        Text(
            text = "${params.outputResolution.label} · 30 fps",
            style = VisualLabTypography.Caption.copy(fontSize = 11.sp)
        )
    }
}
