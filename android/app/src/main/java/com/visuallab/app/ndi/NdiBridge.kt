package com.visuallab.app.ndi

import com.visuallab.app.BuildConfig
import java.nio.ByteBuffer

object NdiBridge {
    val loaded: Boolean = try {
        if (BuildConfig.NDI_ENABLED) {
            System.loadLibrary("ndi")
            System.loadLibrary("ndi_bridge")
            true
        } else {
            false
        }
    } catch (t: Throwable) {
        false
    }

    external fun nativeStart(name: String): Boolean
    external fun nativeSendFrame(buffer: ByteBuffer, width: Int, height: Int): Boolean
    external fun nativeStop()
    external fun nativeConnections(): Int
}
