package com.visuallab.app.render

import android.opengl.GLES30
import java.nio.ByteBuffer
import kotlin.math.ln

class FluidSim {

    data class FboTex(
        val fbo: Int,
        val texture: Int,
        val width: Int,
        val height: Int
    )

    private val simWidth = 228
    private val simHeight = 128
    private val dyeWidth = 1024
    private val dyeHeight = 576

    val simTexelX = 1.0f / simWidth
    val simTexelY = 1.0f / simHeight
    val dyeTexelX = 1.0f / dyeWidth
    val dyeTexelY = 1.0f / dyeHeight

    private var internalFormat = GLES30.GL_RGBA16F
    private var texFormat = GLES30.GL_RGBA
    private var texType = GLES30.GL_HALF_FLOAT

    private lateinit var velFbo: Array<FboTex>
    private lateinit var dyeFbo: Array<FboTex>
    private lateinit var presFbo: Array<FboTex>
    private lateinit var curlFbo: FboTex
    private lateinit var divFbo: FboTex

    private var curVel = 0
    private var curDye = 0
    private var curPres = 0

    // Program handles
    private var progCurl = 0
    private var progVorticity = 0
    private var progDivergence = 0
    private var progClear = 0
    private var progPressure = 0
    private var progGradient = 0
    private var progAdvect = 0
    private var progSplat = 0

    private var vao = 0
    private var initialized = false

    fun init() {
        if (initialized) return

        checkExtensionSupport()

        val vaos = IntArray(1)
        GLES30.glGenVertexArrays(1, vaos, 0)
        vao = vaos[0]

        velFbo = arrayOf(createFbo(simWidth, simHeight), createFbo(simWidth, simHeight))
        dyeFbo = arrayOf(createFbo(dyeWidth, dyeHeight), createFbo(dyeWidth, dyeHeight))
        presFbo = arrayOf(createFbo(simWidth, simHeight), createFbo(simWidth, simHeight))
        curlFbo = createFbo(simWidth, simHeight)
        divFbo = createFbo(simWidth, simHeight)

        progCurl = createProgram(Shaders.FRAGMENT_CURL)
        progVorticity = createProgram(Shaders.FRAGMENT_VORTICITY)
        progDivergence = createProgram(Shaders.FRAGMENT_DIVERGENCE)
        progClear = createProgram(Shaders.FRAGMENT_CLEAR)
        progPressure = createProgram(Shaders.FRAGMENT_PRESSURE)
        progGradient = createProgram(Shaders.FRAGMENT_GRADIENT)
        progAdvect = createProgram(Shaders.FRAGMENT_ADVECT)
        progSplat = createProgram(Shaders.FRAGMENT_SPLAT)

        clearAll()
        initialized = true
    }

    private fun checkExtensionSupport() {
        val extensions = GLES30.glGetString(GLES30.GL_EXTENSIONS) ?: ""
        val supportsHalfFloat = extensions.contains("GL_EXT_color_buffer_half_float") ||
                extensions.contains("GL_EXT_color_buffer_float") ||
                extensions.contains("GL_OES_texture_half_float")
        if (!supportsHalfFloat) {
            internalFormat = GLES30.GL_RGBA8
            texFormat = GLES30.GL_RGBA
            texType = GLES30.GL_UNSIGNED_BYTE
        }
    }

    private fun createFbo(w: Int, h: Int): FboTex {
        val textures = IntArray(1)
        GLES30.glGenTextures(1, textures, 0)
        val tex = textures[0]
        GLES30.glBindTexture(GLES30.GL_TEXTURE_2D, tex)
        GLES30.glTexImage2D(
            GLES30.GL_TEXTURE_2D, 0, internalFormat, w, h, 0,
            texFormat, texType, null as ByteBuffer?
        )
        GLES30.glTexParameteri(GLES30.GL_TEXTURE_2D, GLES30.GL_TEXTURE_MIN_FILTER, GLES30.GL_LINEAR)
        GLES30.glTexParameteri(GLES30.GL_TEXTURE_2D, GLES30.GL_TEXTURE_MAG_FILTER, GLES30.GL_LINEAR)
        GLES30.glTexParameteri(GLES30.GL_TEXTURE_2D, GLES30.GL_TEXTURE_WRAP_S, GLES30.GL_CLAMP_TO_EDGE)
        GLES30.glTexParameteri(GLES30.GL_TEXTURE_2D, GLES30.GL_TEXTURE_WRAP_T, GLES30.GL_CLAMP_TO_EDGE)

        val fbos = IntArray(1)
        GLES30.glGenFramebuffers(1, fbos, 0)
        val fbo = fbos[0]
        GLES30.glBindFramebuffer(GLES30.GL_FRAMEBUFFER, fbo)
        GLES30.glFramebufferTexture2D(
            GLES30.GL_FRAMEBUFFER, GLES30.GL_COLOR_ATTACHMENT0,
            GLES30.GL_TEXTURE_2D, tex, 0
        )
        GLES30.glBindFramebuffer(GLES30.GL_FRAMEBUFFER, 0)

        return FboTex(fbo, tex, w, h)
    }

    fun clearAll() {
        if (!::velFbo.isInitialized) return
        val allFbos = listOf(
            velFbo[0], velFbo[1], dyeFbo[0], dyeFbo[1],
            presFbo[0], presFbo[1], curlFbo, divFbo
        )
        for (fboTex in allFbos) {
            GLES30.glBindFramebuffer(GLES30.GL_FRAMEBUFFER, fboTex.fbo)
            GLES30.glViewport(0, 0, fboTex.width, fboTex.height)
            GLES30.glClearColor(0f, 0f, 0f, 0f)
            GLES30.glClear(GLES30.GL_COLOR_BUFFER_BIT)
        }
        GLES30.glBindFramebuffer(GLES30.GL_FRAMEBUFFER, 0)
    }

    val currentDyeTexture: Int
        get() = if (::dyeFbo.isInitialized) dyeFbo[curDye].texture else 0

    fun addSplat(
        u: Float,
        v: Float,
        dx: Float,
        dy: Float,
        colorR: Float,
        colorG: Float,
        colorB: Float,
        brushSize: Int
    ) {
        val aspectSim = simWidth.toFloat() / simHeight.toFloat()
        val radioBase = 0.25f * brushSize / 60.0f
        val radioCorregido = (radioBase / 100.0f) * aspectSim
        val pointY = 1.0f - v

        // Splat Velocity
        val otherVel = 1 - curVel
        drawQuadPass(
            progSplat, velFbo[otherVel], velFbo[curVel].texture, 0,
            pA = floatArrayOf(simTexelX, simTexelY, 0f, 0f),
            pB = floatArrayOf(u, pointY, aspectSim, radioCorregido),
            pC = floatArrayOf(dx, dy, 0f, 0f)
        )
        curVel = otherVel

        // Splat Dye
        val otherDye = 1 - curDye
        drawQuadPass(
            progSplat, dyeFbo[otherDye], dyeFbo[curDye].texture, 0,
            pA = floatArrayOf(dyeTexelX, dyeTexelY, 0f, 0f),
            pB = floatArrayOf(u, pointY, aspectSim, radioCorregido),
            pC = floatArrayOf(colorR, colorG, colorB, 0f)
        )
        curDye = otherDye
    }

    fun step(dt: Float, duration: Float) {
        val clampedDt = dt.coerceIn(0.001f, 0.1f)

        // 1. Curl
        drawQuadPass(
            progCurl, curlFbo, velFbo[curVel].texture, 0,
            pA = floatArrayOf(simTexelX, simTexelY, 0f, 0f)
        )

        // 2. Vorticity
        val otherVel1 = 1 - curVel
        drawQuadPass(
            progVorticity, velFbo[otherVel1], velFbo[curVel].texture, curlFbo.texture,
            pA = floatArrayOf(simTexelX, simTexelY, clampedDt, 0f),
            pC = floatArrayOf(0f, 0f, 0f, 30.0f)
        )
        curVel = otherVel1

        // 3. Divergence
        drawQuadPass(
            progDivergence, divFbo, velFbo[curVel].texture, 0,
            pA = floatArrayOf(simTexelX, simTexelY, 0f, 0f)
        )

        // 4. Clear pressure (decay pressure)
        val otherPres1 = 1 - curPres
        drawQuadPass(
            progClear, presFbo[otherPres1], presFbo[curPres].texture, 0,
            pA = floatArrayOf(simTexelX, simTexelY, 0f, 0.8f)
        )
        curPres = otherPres1

        // 5. Pressure (Jacobi 20 iterations)
        repeat(20) {
            val nextPres = 1 - curPres
            drawQuadPass(
                progPressure, presFbo[nextPres], presFbo[curPres].texture, divFbo.texture,
                pA = floatArrayOf(simTexelX, simTexelY, 0f, 0f)
            )
            curPres = nextPres
        }

        // 6. Gradient subtract
        val otherVel2 = 1 - curVel
        drawQuadPass(
            progGradient, velFbo[otherVel2], presFbo[curPres].texture, velFbo[curVel].texture,
            pA = floatArrayOf(simTexelX, simTexelY, 0f, 0f)
        )
        curVel = otherVel2

        // 7. Advect velocity
        val otherVel3 = 1 - curVel
        drawQuadPass(
            progAdvect, velFbo[otherVel3], velFbo[curVel].texture, velFbo[curVel].texture,
            pA = floatArrayOf(simTexelX, simTexelY, clampedDt, 0.2f),
            pB = floatArrayOf(simTexelX, simTexelY, 0f, 0f)
        )
        curVel = otherVel3

        // 8. Advect dye
        val otherDye = 1 - curDye
        val dyeDecay = (ln(2.0) / duration.coerceAtLeast(0.1f)).toFloat()
        drawQuadPass(
            progAdvect, dyeFbo[otherDye], velFbo[curVel].texture, dyeFbo[curDye].texture,
            pA = floatArrayOf(dyeTexelX, dyeTexelY, clampedDt, dyeDecay),
            pB = floatArrayOf(simTexelX, simTexelY, 0f, 0f)
        )
        curDye = otherDye
    }

    private fun drawQuadPass(
        program: Int,
        target: FboTex,
        tex0: Int,
        tex1: Int,
        pA: FloatArray = floatArrayOf(0f, 0f, 0f, 0f),
        pB: FloatArray = floatArrayOf(0f, 0f, 0f, 0f),
        pC: FloatArray = floatArrayOf(0f, 0f, 0f, 0f)
    ) {
        GLES30.glBindFramebuffer(GLES30.GL_FRAMEBUFFER, target.fbo)
        GLES30.glViewport(0, 0, target.width, target.height)
        GLES30.glDisable(GLES30.GL_BLEND)

        GLES30.glUseProgram(program)

        val uTex0Loc = GLES30.glGetUniformLocation(program, "uTex0")
        val uTex1Loc = GLES30.glGetUniformLocation(program, "uTex1")
        val pALoc = GLES30.glGetUniformLocation(program, "pA")
        val pBLoc = GLES30.glGetUniformLocation(program, "pB")
        val pCLoc = GLES30.glGetUniformLocation(program, "pC")

        GLES30.glActiveTexture(GLES30.GL_TEXTURE0)
        GLES30.glBindTexture(GLES30.GL_TEXTURE_2D, tex0)
        if (uTex0Loc >= 0) GLES30.glUniform1i(uTex0Loc, 0)

        if (tex1 > 0) {
            GLES30.glActiveTexture(GLES30.GL_TEXTURE1)
            GLES30.glBindTexture(GLES30.GL_TEXTURE_2D, tex1)
            if (uTex1Loc >= 0) GLES30.glUniform1i(uTex1Loc, 1)
        }

        if (pALoc >= 0) GLES30.glUniform4f(pALoc, pA[0], pA[1], pA[2], pA[3])
        if (pBLoc >= 0) GLES30.glUniform4f(pBLoc, pB[0], pB[1], pB[2], pB[3])
        if (pCLoc >= 0) GLES30.glUniform4f(pCLoc, pC[0], pC[1], pC[2], pC[3])

        GLES30.glBindVertexArray(vao)
        GLES30.glDrawArrays(GLES30.GL_TRIANGLES, 0, 3)
        GLES30.glBindVertexArray(0)

        GLES30.glBindFramebuffer(GLES30.GL_FRAMEBUFFER, 0)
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
            throw RuntimeException("Error linking fluid program: $log")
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
            throw RuntimeException("Error compiling fluid shader ($type): $log")
        }
        return shader
    }
}
