package com.visuallab.app.ndi

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.util.concurrent.ArrayBlockingQueue
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicBoolean

sealed class NdiStatus {
    object Disabled : NdiStatus()
    object Stopped : NdiStatus()
    object Starting : NdiStatus()
    data class Running(val connections: Int) : NdiStatus()
    data class Error(val message: String) : NdiStatus()
}

class NdiSenderService(val sourceName: String = "Visual Lab (Android)") {

    data class Frame(val width: Int, val height: Int, val buffer: ByteBuffer)

    var status: NdiStatus by mutableStateOf(
        if (NdiBridge.loaded) NdiStatus.Stopped else NdiStatus.Disabled
    )
        private set

    private val queue = ArrayBlockingQueue<Frame>(2)
    private val isRunning = AtomicBoolean(false)
    private var workerThread: Thread? = null

    fun start() {
        if (!NdiBridge.loaded) {
            status = NdiStatus.Disabled
            return
        }
        if (isRunning.get()) return

        status = NdiStatus.Starting
        isRunning.set(true)

        workerThread = Thread({
            try {
                val started = NdiBridge.nativeStart(sourceName)
                if (!started) {
                    status = NdiStatus.Error("No se pudo iniciar el SDK NDI")
                    isRunning.set(false)
                    return@Thread
                }

                status = NdiStatus.Running(0)
                var lastConnCheckMs = 0L

                while (isRunning.get()) {
                    val frame = queue.poll(250, TimeUnit.MILLISECONDS)
                    if (frame != null) {
                        NdiBridge.nativeSendFrame(frame.buffer, frame.width, frame.height)
                    }

                    val now = System.currentTimeMillis()
                    if (now - lastConnCheckMs >= 500) {
                        lastConnCheckMs = now
                        val conns = NdiBridge.nativeConnections()
                        status = NdiStatus.Running(conns)
                    }
                }
            } catch (t: Throwable) {
                status = NdiStatus.Error(t.message ?: "Error desconocido en NDI")
            } finally {
                NdiBridge.nativeStop()
                status = NdiStatus.Stopped
                isRunning.set(false)
            }
        }, "NdiSenderThread").apply { start() }
    }

    fun stop() {
        if (!isRunning.get()) return
        isRunning.set(false)
        workerThread?.interrupt()
        workerThread = null
    }

    fun offerFrame(width: Int, height: Int, srcBuffer: ByteBuffer) {
        if (!isRunning.get() || !NdiBridge.loaded) return

        val copySize = width * height * 4
        val copyBuffer = ByteBuffer.allocateDirect(copySize).order(ByteOrder.nativeOrder())
        srcBuffer.rewind()
        copyBuffer.put(srcBuffer)
        copyBuffer.rewind()
        srcBuffer.rewind()

        val frame = Frame(width, height, copyBuffer)
        if (!queue.offer(frame)) {
            queue.poll() // Drop oldest frame
            queue.offer(frame)
        }
    }
}
