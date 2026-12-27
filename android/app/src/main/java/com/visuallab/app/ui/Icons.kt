package com.visuallab.app.ui

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.path
import androidx.compose.ui.unit.dp

object LabIcons {
    val Image: ImageVector by lazy {
        ImageVector.Builder(
            name = "Image",
            defaultWidth = 24.dp,
            defaultHeight = 24.dp,
            viewportWidth = 24f,
            viewportHeight = 24f
        ).path(fill = SolidColor(Color.White)) {
            moveTo(21f, 19f)
            lineTo(3f, 19f)
            lineTo(3f, 5f)
            lineTo(21f, 5f)
            close()
            moveTo(8.5f, 13.5f)
            lineTo(11f, 16.5f)
            lineTo(14.5f, 12f)
            lineTo(19f, 18f)
            lineTo(5f, 18f)
            close()
        }.build()
    }

    val GridOn: ImageVector by lazy {
        ImageVector.Builder(
            name = "GridOn",
            defaultWidth = 24.dp,
            defaultHeight = 24.dp,
            viewportWidth = 24f,
            viewportHeight = 24f
        ).path(fill = SolidColor(Color.White)) {
            moveTo(20f, 2f)
            lineTo(4f, 2f)
            curveTo(2.9f, 2f, 2f, 2.9f, 2f, 4f)
            lineTo(2f, 20f)
            curveTo(2f, 21.1f, 2.9f, 22f, 4f, 22f)
            lineTo(20f, 22f)
            curveTo(21.1f, 22f, 22f, 21.1f, 22f, 20f)
            lineTo(22f, 4f)
            curveTo(22f, 2.9f, 21.1f, 2f, 20f, 2f)
            close()
            moveTo(8f, 20f)
            lineTo(4f, 20f)
            lineTo(4f, 16f)
            lineTo(8f, 16f)
            close()
            moveTo(8f, 14f)
            lineTo(4f, 14f)
            lineTo(4f, 10f)
            lineTo(8f, 10f)
            close()
            moveTo(8f, 8f)
            lineTo(4f, 8f)
            lineTo(4f, 4f)
            lineTo(8f, 4f)
            close()
            moveTo(14f, 20f)
            lineTo(10f, 20f)
            lineTo(10f, 16f)
            lineTo(14f, 16f)
            close()
            moveTo(14f, 14f)
            lineTo(10f, 14f)
            lineTo(10f, 10f)
            lineTo(14f, 10f)
            close()
            moveTo(14f, 8f)
            lineTo(10f, 8f)
            lineTo(10f, 4f)
            lineTo(14f, 4f)
            close()
            moveTo(20f, 20f)
            lineTo(16f, 20f)
            lineTo(16f, 16f)
            lineTo(20f, 16f)
            close()
            moveTo(20f, 14f)
            lineTo(16f, 14f)
            lineTo(16f, 10f)
            lineTo(20f, 10f)
            close()
            moveTo(20f, 8f)
            lineTo(16f, 8f)
            lineTo(16f, 4f)
            lineTo(20f, 4f)
            close()
        }.build()
    }

    val Smoke: ImageVector by lazy {
        ImageVector.Builder(
            name = "Smoke",
            defaultWidth = 24.dp,
            defaultHeight = 24.dp,
            viewportWidth = 24f,
            viewportHeight = 24f
        ).path(fill = SolidColor(Color.White)) {
            moveTo(19.35f, 10.04f)
            curveTo(18.67f, 6.59f, 15.64f, 4f, 12f, 4f)
            curveTo(9.11f, 4f, 6.6f, 5.64f, 5.35f, 8.04f)
            curveTo(2.34f, 8.36f, 0f, 10.91f, 0f, 14f)
            curveTo(0f, 17.31f, 2.69f, 20f, 6f, 20f)
            lineTo(19f, 20f)
            curveTo(21.76f, 20f, 24f, 17.76f, 24f, 15f)
            curveTo(24f, 12.36f, 21.95f, 10.22f, 19.35f, 10.04f)
            close()
        }.build()
    }

    val Fire: ImageVector by lazy {
        ImageVector.Builder(
            name = "Fire",
            defaultWidth = 24.dp,
            defaultHeight = 24.dp,
            viewportWidth = 24f,
            viewportHeight = 24f
        ).path(fill = SolidColor(Color.White)) {
            moveTo(12.0f, 2.0f)
            curveTo(12.0f, 2.0f, 7.0f, 7.0f, 7.0f, 13.0f)
            curveTo(7.0f, 15.76f, 9.24f, 18.0f, 12.0f, 18.0f)
            curveTo(14.76f, 18.0f, 17.0f, 15.76f, 17.0f, 13.0f)
            curveTo(17.0f, 7.0f, 12.0f, 2.0f, 12.0f, 2.0f)
            close()
            moveTo(12.0f, 22.0f)
            curveTo(16.97f, 22.0f, 21.0f, 17.97f, 21.0f, 13.0f)
            curveTo(21.0f, 7.5f, 16.5f, 3.5f, 13.5f, 1.0f)
            curveTo(13.1f, 0.7f, 12.5f, 1.0f, 12.5f, 1.5f)
            curveTo(12.5f, 3.5f, 11.5f, 5.5f, 9.5f, 7.0f)
            curveTo(7.5f, 8.5f, 3.0f, 11.5f, 3.0f, 16.0f)
            curveTo(3.0f, 19.31f, 5.69f, 22.0f, 9.0f, 22.0f)
            close()
        }.build()
    }

    val Cast: ImageVector by lazy {
        ImageVector.Builder(
            name = "Cast",
            defaultWidth = 24.dp,
            defaultHeight = 24.dp,
            viewportWidth = 24f,
            viewportHeight = 24f
        ).path(fill = SolidColor(Color.White)) {
            moveTo(21f, 3f)
            lineTo(3f, 3f)
            curveTo(1.9f, 3f, 1f, 3.9f, 1f, 5f)
            lineTo(1f, 8f)
            lineTo(3f, 8f)
            lineTo(3f, 5f)
            lineTo(21f, 5f)
            lineTo(21f, 19f)
            lineTo(14f, 19f)
            lineTo(14f, 21f)
            lineTo(21f, 21f)
            curveTo(22.1f, 21f, 23f, 20.1f, 23f, 19f)
            lineTo(23f, 5f)
            curveTo(23f, 3.9f, 22.1f, 3f, 21f, 3f)
            close()
            moveTo(1f, 18f)
            lineTo(1f, 21f)
            lineTo(4f, 21f)
            curveTo(4f, 19.34f, 2.66f, 18f, 1f, 18f)
            close()
            moveTo(1f, 14f)
            lineTo(1f, 16f)
            curveTo(3.76f, 16f, 6f, 18.24f, 6f, 21f)
            lineTo(8f, 21f)
            curveTo(8f, 17.13f, 4.87f, 14f, 1f, 14f)
            close()
            moveTo(1f, 10f)
            lineTo(1f, 12f)
            curveTo(5.97f, 12f, 10f, 16.03f, 10f, 21f)
            lineTo(12f, 21f)
            curveTo(12f, 14.92f, 7.08f, 10f, 1f, 10f)
            close()
        }.build()
    }
}
