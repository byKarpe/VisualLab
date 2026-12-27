package com.visuallab.app.render

import android.view.MotionEvent

data class SplatInput(
    val u: Float,
    val v: Float,
    val dx: Float,
    val dy: Float
)

class PointerTracker {
    private var activePointerId: Int = INVALID_POINTER_ID
    private var lastU: Float = 0f
    private var lastV: Float = 0f
    private var tracking: Boolean = false

    companion object {
        const val INVALID_POINTER_ID = -1
        const val SPLAT_FORCE = 6000.0f
        const val ASPECT = 228.0f / 128.0f
    }

    fun handleTouchEvent(event: MotionEvent, viewWidth: Int, viewHeight: Int): List<SplatInput> {
        if (viewWidth <= 0 || viewHeight <= 0) return emptyList()

        val action = event.actionMasked
        return when (action) {
            MotionEvent.ACTION_DOWN -> {
                val pointerId = event.getPointerId(0)
                processPointerDown(pointerId, event.x, event.y, viewWidth, viewHeight)
            }
            MotionEvent.ACTION_MOVE -> {
                if (!tracking) return emptyList()
                val pointerIndex = event.findPointerIndex(activePointerId)
                if (pointerIndex >= 0) {
                    processPointerMove(event.getX(pointerIndex), event.getY(pointerIndex), viewWidth, viewHeight)
                } else {
                    emptyList()
                }
            }
            MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                reset()
                emptyList()
            }
            MotionEvent.ACTION_POINTER_UP -> {
                val pointerIndex = event.actionIndex
                val pointerId = event.getPointerId(pointerIndex)
                if (pointerId == activePointerId) {
                    reset()
                }
                emptyList()
            }
            else -> emptyList()
        }
    }

    fun processPointerDown(pointerId: Int, x: Float, y: Float, viewWidth: Int, viewHeight: Int): List<SplatInput> {
        activePointerId = pointerId
        val u = (x / viewWidth).coerceIn(0f, 1f)
        val v = (y / viewHeight).coerceIn(0f, 1f)
        lastU = u
        lastV = v
        tracking = true

        // Gentle puff on first touch
        val dx = (u - 0.5f) * 120.0f
        val dy = -70.0f
        return listOf(SplatInput(u, v, dx, dy))
    }

    fun processPointerMove(x: Float, y: Float, viewWidth: Int, viewHeight: Int): List<SplatInput> {
        if (!tracking) return emptyList()
        val u = (x / viewWidth).coerceIn(0f, 1f)
        val v = (y / viewHeight).coerceIn(0f, 1f)
        val du = u - lastU
        val dv = v - lastV

        return if (du != 0f || dv != 0f) {
            val dx = du * SPLAT_FORCE
            val dy = (dv / ASPECT) * SPLAT_FORCE
            lastU = u
            lastV = v
            listOf(SplatInput(u, v, dx, dy))
        } else {
            emptyList()
        }
    }

    fun reset() {
        activePointerId = INVALID_POINTER_ID
        lastU = 0f
        lastV = 0f
        tracking = false
    }
}
