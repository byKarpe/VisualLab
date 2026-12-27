package com.visuallab.app.render

import android.graphics.Bitmap
import android.opengl.GLES30
import android.opengl.GLUtils
import android.opengl.GLSurfaceView
import android.os.SystemClock
import android.view.MotionEvent
import com.visuallab.app.ndi.NdiSenderService
import com.visuallab.app.state.LabParams
import com.visuallab.app.state.OutputResolution
import com.visuallab.app.state.SmokeColorOption
import java.nio.ByteBuffer
import java.nio.ByteOrder
import javax.microedition.khronos.egl.EGLConfig
import javax.microedition.khronos.opengles.GL10

class GlRenderer(private val senderService: NdiSenderService? = null) : GLSurfaceView.Renderer {

    @Volatile
    var params: LabParams = LabParams()

    private val pointerTracker = PointerTracker()
    private val fluidSim = FluidSim()

    private var pendingBitmap: Bitmap? = null
    private var pendingClearImage = false
    private var pendingClearFluid = false
    private var pendingResolution: OutputResolution? = null
    private val touchQueue = mutableListOf<MotionEvent>()

    private var sourceTex = 0
    private var sourceWidth = 0
    private var sourceHeight = 0

    private var sceneFbo = 0
    private var sceneTex = 0
    private var currentResWidth = 1280
    private var currentResHeight = 720

    private var viewWidth = 1280
    private var viewHeight = 720

    private var progScene = 0
    private var progBlit = 0
    private var vao = 0

    private var startTimeMs = SystemClock.uptimeMillis()
    private var lastFrameTimeMs = startTimeMs
    private var lastNdiSendMs = 0L

    private var readBuffer: ByteBuffer? = null

    override fun onSurfaceCreated(gl: GL10?, config: EGLConfig?) {
        GLES30.glClearColor(0f, 0f, 0f, 1f)

        val vaos = IntArray(1)
        GLES30.glGenVertexArrays(1, vaos, 0)
        vao = vaos[0]

        progScene = createProgram(Shaders.FRAGMENT_SCENE)
        progBlit = createProgram(Shaders.FRAGMENT_BLIT)

        sourceTex = createEmptyTexture()
        fluidSim.init()

        createSceneFbo(params.outputResolution.width, params.outputResolution.height)
    }

    override fun onSurfaceChanged(gl: GL10?, width: Int, height: Int) {
        viewWidth = width
        viewHeight = height
    }

    override fun onDrawFrame(gl: GL10?) {
        val now = SystemClock.uptimeMillis()
        val dt = ((now - lastFrameTimeMs) / 1000.0f).coerceIn(0.001f, 0.1f)
        lastFrameTimeMs = now
        val time = (now - startTimeMs) / 1000.0f

        processPendingEvents()

        // Handle Touch Inputs
        val pendingSplats = synchronized(touchQueue) {
            val list = mutableListOf<SplatInput>()
            for (ev in touchQueue) {
                list.addAll(pointerTracker.handleTouchEvent(ev, viewWidth, viewHeight))
                ev.recycle()
            }
            touchQueue.clear()
            list
        }

        // Apply Splats to Fluid Simulation
        for (splat in pendingSplats) {
            val rgb = computeSmokeColor(params.smokeColor, time, params.smokeDensity)
            fluidSim.addSplat(
                splat.u, splat.v, splat.dx, splat.dy,
                rgb[0], rgb[1], rgb[2],
                params.brushSize
            )
        }

        // Step Fluid Simulation
        fluidSim.step(dt, params.smokeDuration)

        // Render Scene to Offscreen FBO
        renderScene(time)

        // Blit FBO to Screen Framebuffer
        renderBlit()

        // Readback for NDI if active
        if (params.ndiActive && senderService != null) {
            if (now - lastNdiSendMs >= 33) {
                lastNdiSendMs = now
                readPixelsAndSend()
            }
        }
    }

    private fun processPendingEvents() {
        if (pendingClearImage) {
            pendingClearImage = false
            sourceWidth = 0
            sourceHeight = 0
            if (sourceTex > 0) {
                GLES30.glDeleteTextures(1, intArrayOf(sourceTex), 0)
                sourceTex = createEmptyTexture()
            }
        }

        pendingBitmap?.let { bmp ->
            sourceWidth = bmp.width
            sourceHeight = bmp.height
            if (sourceTex > 0) {
                GLES30.glDeleteTextures(1, intArrayOf(sourceTex), 0)
            }
            val textures = IntArray(1)
            GLES30.glGenTextures(1, textures, 0)
            sourceTex = textures[0]
            GLES30.glBindTexture(GLES30.GL_TEXTURE_2D, sourceTex)
            GLUtils.texImage2D(GLES30.GL_TEXTURE_2D, 0, bmp, 0)
            GLES30.glTexParameteri(GLES30.GL_TEXTURE_2D, GLES30.GL_TEXTURE_MIN_FILTER, GLES30.GL_LINEAR)
            GLES30.glTexParameteri(GLES30.GL_TEXTURE_2D, GLES30.GL_TEXTURE_MAG_FILTER, GLES30.GL_LINEAR)
            GLES30.glTexParameteri(GLES30.GL_TEXTURE_2D, GLES30.GL_TEXTURE_WRAP_S, GLES30.GL_CLAMP_TO_EDGE)
            GLES30.glTexParameteri(GLES30.GL_TEXTURE_2D, GLES30.GL_TEXTURE_WRAP_T, GLES30.GL_CLAMP_TO_EDGE)
            bmp.recycle()
            pendingBitmap = null
        }

        if (pendingClearFluid) {
            pendingClearFluid = false
            fluidSim.clearAll()
        }

        pendingResolution?.let { res ->
            if (res.width != currentResWidth || res.height != currentResHeight) {
                createSceneFbo(res.width, res.height)
            }
            pendingResolution = null
        }
    }

    private fun renderScene(time: Float) {
        GLES30.glBindFramebuffer(GLES30.GL_FRAMEBUFFER, sceneFbo)
        GLES30.glViewport(0, 0, currentResWidth, currentResHeight)
        GLES30.glDisable(GLES30.GL_BLEND)

        GLES30.glUseProgram(progScene)

        val uSourceLoc = GLES30.glGetUniformLocation(progScene, "uSource")
        val uDyeLoc = GLES30.glGetUniformLocation(progScene, "uDye")
        val uCanvasLoc = GLES30.glGetUniformLocation(progScene, "uCanvas")
        val uPixelLoc = GLES30.glGetUniformLocation(progScene, "uPixel")
        val uFireLoc = GLES30.glGetUniformLocation(progScene, "uFire")
        val uImageLoc = GLES30.glGetUniformLocation(progScene, "uImage")

        GLES30.glActiveTexture(GLES30.GL_TEXTURE0)
        GLES30.glBindTexture(GLES30.GL_TEXTURE_2D, sourceTex)
        if (uSourceLoc >= 0) GLES30.glUniform1i(uSourceLoc, 0)

        GLES30.glActiveTexture(GLES30.GL_TEXTURE1)
        GLES30.glBindTexture(GLES30.GL_TEXTURE_2D, fluidSim.currentDyeTexture)
        if (uDyeLoc >= 0) GLES30.glUniform1i(uDyeLoc, 1)

        val hasImg = if (params.hasImage && sourceWidth > 0 && sourceHeight > 0) 1.0f else 0.0f
        if (uCanvasLoc >= 0) {
            GLES30.glUniform4f(uCanvasLoc, currentResWidth.toFloat(), currentResHeight.toFloat(), time, hasImg)
        }

        if (uPixelLoc >= 0) {
            val ditherVal = if (params.dither) 1.0f else 0.0f
            GLES30.glUniform4f(uPixelLoc, params.pixelSize.toFloat(), params.colorLevels.toFloat(), ditherVal, params.hueCycle)
        }

        if (uFireLoc >= 0) {
            GLES30.glUniform4f(uFireLoc, params.fireIntensity, params.fireSpeed, params.firePalette.toFloat(), 0.0f)
        }

        if (uImageLoc >= 0) {
            val aspect = if (sourceHeight > 0) sourceWidth.toFloat() / sourceHeight.toFloat() else 1.0f
            GLES30.glUniform4f(uImageLoc, sourceWidth.toFloat(), sourceHeight.toFloat(), aspect, 0.0f)
        }

        GLES30.glBindVertexArray(vao)
        GLES30.glDrawArrays(GLES30.GL_TRIANGLES, 0, 3)
        GLES30.glBindVertexArray(0)

        GLES30.glBindFramebuffer(GLES30.GL_FRAMEBUFFER, 0)
    }

    private fun renderBlit() {
        GLES30.glBindFramebuffer(GLES30.GL_FRAMEBUFFER, 0)
        GLES30.glViewport(0, 0, viewWidth, viewHeight)
        GLES30.glDisable(GLES30.GL_BLEND)

        GLES30.glUseProgram(progBlit)
        val uSceneLoc = GLES30.glGetUniformLocation(progBlit, "uScene")

        GLES30.glActiveTexture(GLES30.GL_TEXTURE0)
        GLES30.glBindTexture(GLES30.GL_TEXTURE_2D, sceneTex)
        if (uSceneLoc >= 0) GLES30.glUniform1i(uSceneLoc, 0)

        GLES30.glBindVertexArray(vao)
        GLES30.glDrawArrays(GLES30.GL_TRIANGLES, 0, 3)
        GLES30.glBindVertexArray(0)
    }

    private fun readPixelsAndSend() {
        val size = currentResWidth * currentResHeight * 4
        if (readBuffer == null || readBuffer!!.capacity() != size) {
            readBuffer = ByteBuffer.allocateDirect(size).order(ByteOrder.nativeOrder())
        }
        val buf = readBuffer!!
        buf.rewind()

        GLES30.glBindFramebuffer(GLES30.GL_FRAMEBUFFER, sceneFbo)
        GLES30.glReadPixels(
            0, 0, currentResWidth, currentResHeight,
            GLES30.GL_RGBA, GLES30.GL_UNSIGNED_BYTE, buf
        )
        GLES30.glBindFramebuffer(GLES30.GL_FRAMEBUFFER, 0)

        senderService?.offerFrame(currentResWidth, currentResHeight, buf)
    }

    private fun createSceneFbo(w: Int, h: Int) {
        if (sceneFbo > 0) {
            GLES30.glDeleteFramebuffers(1, intArrayOf(sceneFbo), 0)
            GLES30.glDeleteTextures(1, intArrayOf(sceneTex), 0)
        }
        currentResWidth = w
        currentResHeight = h

        val textures = IntArray(1)
        GLES30.glGenTextures(1, textures, 0)
        sceneTex = textures[0]
        GLES30.glBindTexture(GLES30.GL_TEXTURE_2D, sceneTex)
        GLES30.glTexImage2D(
            GLES30.GL_TEXTURE_2D, 0, GLES30.GL_RGBA8, w, h, 0,
            GLES30.GL_RGBA, GLES30.GL_UNSIGNED_BYTE, null as ByteBuffer?
        )
        GLES30.glTexParameteri(GLES30.GL_TEXTURE_2D, GLES30.GL_TEXTURE_MIN_FILTER, GLES30.GL_LINEAR)
        GLES30.glTexParameteri(GLES30.GL_TEXTURE_2D, GLES30.GL_TEXTURE_MAG_FILTER, GLES30.GL_LINEAR)
        GLES30.glTexParameteri(GLES30.GL_TEXTURE_2D, GLES30.GL_TEXTURE_WRAP_S, GLES30.GL_CLAMP_TO_EDGE)
        GLES30.glTexParameteri(GLES30.GL_TEXTURE_2D, GLES30.GL_TEXTURE_WRAP_T, GLES30.GL_CLAMP_TO_EDGE)

        val fbos = IntArray(1)
        GLES30.glGenFramebuffers(1, fbos, 0)
        sceneFbo = fbos[0]
        GLES30.glBindFramebuffer(GLES30.GL_FRAMEBUFFER, sceneFbo)
        GLES30.glFramebufferTexture2D(
            GLES30.GL_FRAMEBUFFER, GLES30.GL_COLOR_ATTACHMENT0,
            GLES30.GL_TEXTURE_2D, sceneTex, 0
        )
        GLES30.glBindFramebuffer(GLES30.GL_FRAMEBUFFER, 0)
        readBuffer = null
    }

    private fun createEmptyTexture(): Int {
        val textures = IntArray(1)
        GLES30.glGenTextures(1, textures, 0)
        val tex = textures[0]
        GLES30.glBindTexture(GLES30.GL_TEXTURE_2D, tex)
        val pixel = ByteBuffer.allocateDirect(4).put(byteArrayOf(0, 0, 0, 255.toByte()))
        pixel.rewind()
        GLES30.glTexImage2D(
            GLES30.GL_TEXTURE_2D, 0, GLES30.GL_RGBA8, 1, 1, 0,
            GLES30.GL_RGBA, GLES30.GL_UNSIGNED_BYTE, pixel
        )
        return tex
    }

    fun setImage(bitmap: Bitmap) {
        pendingBitmap = bitmap
    }

    fun clearImage() {
        pendingClearImage = true
    }

    fun clearFluid() {
        pendingClearFluid = true
    }

    fun setResolution(res: OutputResolution) {
        pendingResolution = res
    }

    fun onTouch(event: MotionEvent) {
        synchronized(touchQueue) {
            touchQueue.add(MotionEvent.obtain(event))
        }
    }

    private fun computeSmokeColor(opt: SmokeColorOption, time: Float, density: Float): FloatArray {
        val multiplier = 0.15f * density
        val baseRgb = if (opt == SmokeColorOption.RAINBOW) {
            hsvToRgb(time * 0.16f, 1.0f, 1.0f)
        } else {
            opt.rgb ?: floatArrayOf(1f, 1f, 1f)
        }
        return floatArrayOf(baseRgb[0] * multiplier, baseRgb[1] * multiplier, baseRgb[2] * multiplier)
    }

    private fun hsvToRgb(h: Float, s: Float, v: Float): FloatArray {
        val hue = ((h % 1.0f) + 1.0f) % 1.0f
        val i = (hue * 6.0f).toInt()
        val f = hue * 6.0f - i
        val p = v * (1.0f - s)
        val q = v * (1.0f - f * s)
        val t = v * (1.0f - (1.0f - f) * s)
        return when (i % 6) {
            0 -> floatArrayOf(v, t, p)
            1 -> floatArrayOf(q, v, p)
            2 -> floatArrayOf(p, v, t)
            3 -> floatArrayOf(p, q, v)
            4 -> floatArrayOf(t, p, v)
            else -> floatArrayOf(v, p, q)
        }
    }

    private fun createProgram(fragmentSource: String): Int {
        val vertShader = loadShader(GLES30.GL_VERTEX_SHADER, Shaders.VERTEX_SHADER)
        val fragShader = loadShader(GLES30.GL_FRAGMENT_SHADER, fragmentSource)
        val program = GLES30.glCreateProgram()
        GLES30.glAttachShader(program, vertShader)
        GLES30.glAttachShader(program, fragShader)
        GLES30.glLinkProgram(program)

        val linkStatus = IntArray(1)
        GLES30.glGetProgramiv(program, GLES30.GL_LINK_STATUS, linkStatus, 0)
        if (linkStatus[0] == 0) {
            val log = GLES30.glGetProgramInfoLog(program)
            GLES30.glDeleteProgram(program)
            throw RuntimeException("Error linking scene/blit program: $log")
        }
        return program
    }

    private fun loadShader(type: Int, shaderCode: String): Int {
        val shader = GLES30.glCreateShader(type)
        GLES30.glShaderSource(shader, shaderCode)
        GLES30.glCompileShader(shader)
        val compiled = IntArray(1)
        GLES30.glGetShaderiv(shader, GLES30.GL_COMPILE_STATUS, compiled, 0)
        if (compiled[0] == 0) {
            val log = GLES30.glGetShaderInfoLog(shader)
            GLES30.glDeleteShader(shader)
            throw RuntimeException("Error compiling shader ($type): $log")
        }
        return shader
    }
}
