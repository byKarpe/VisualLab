package com.visuallab.app

import com.visuallab.app.render.PointerTracker
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test

class PointerTrackerTest {

    private lateinit var tracker: PointerTracker

    @Before
    fun setUp() {
        tracker = PointerTracker()
    }

    @Test
    fun testPuffOnTouchDown() {
        val splats = tracker.processPointerDown(0, 400f, 300f, 800, 600)
        assertEquals(1, splats.size)
        val splat = splats[0]
        assertEquals(0.5f, splat.u, 0.001f)
        assertEquals(0.5f, splat.v, 0.001f)
        assertEquals(0f, splat.dx, 0.001f)
        assertEquals(-70f, splat.dy, 0.001f)
    }

    @Test
    fun testMoveCalculatesDeltaAndAspect() {
        tracker.processPointerDown(0, 100f, 100f, 1000, 1000)

        val splats = tracker.processPointerMove(200f, 200f, 1000, 1000)
        assertEquals(1, splats.size)
        val splat = splats[0]
        // du = 0.2 - 0.1 = 0.1 => dx = 0.1 * 6000 = 600
        assertEquals(600f, splat.dx, 0.01f)
        // dv = 0.2 - 0.1 = 0.1 => dy = (0.1 / (228/128)) * 6000 = 336.8421
        val expectedDy = (0.1f / (228.0f / 128.0f)) * 6000.0f
        assertEquals(expectedDy, splat.dy, 0.01f)
    }

    @Test
    fun testQuietPointerEmitsNoSplats() {
        tracker.processPointerDown(0, 100f, 100f, 1000, 1000)
        val splats = tracker.processPointerMove(100f, 100f, 1000, 1000)
        assertTrue(splats.isEmpty())
    }

    @Test
    fun testResetOnUp() {
        tracker.processPointerDown(0, 100f, 100f, 1000, 1000)
        tracker.reset()

        val splats = tracker.processPointerMove(200f, 200f, 1000, 1000)
        assertTrue(splats.isEmpty())
    }
}
