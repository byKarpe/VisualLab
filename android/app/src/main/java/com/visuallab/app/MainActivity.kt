package com.visuallab.app

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.ImageDecoder
import android.net.Uri
import android.net.nsd.NsdManager
import android.net.wifi.WifiManager
import android.os.Build
import android.os.Bundle
import android.provider.OpenableColumns
import android.view.WindowManager
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import com.visuallab.app.ndi.NdiSenderService
import com.visuallab.app.render.GlRenderer
import com.visuallab.app.state.LabParams
import com.visuallab.app.state.NavSection
import com.visuallab.app.ui.VisualLabApp
import com.visuallab.app.ui.VisualLabTheme

open class MainActivity : ComponentActivity() {

    private lateinit var nsdManager: NsdManager
    private var multicastLock: WifiManager.MulticastLock? = null

    private var senderService: NdiSenderService? = null
    private lateinit var renderer: GlRenderer

    private var currentParams by mutableStateOf(LabParams())

    private val pickVisualMediaLauncher = registerForActivityResult(
        ActivityResultContracts.PickVisualMedia()
    ) { uri: Uri? ->
        uri?.let { processPickedImage(it) }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        enableEdgeToEdge()
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        hideSystemBars()

        // NsdManager for NDI mDNS discovery
        nsdManager = getSystemService(Context.NSD_SERVICE) as NsdManager

        // Multicast lock for NDI
        try {
            val wifiManager = applicationContext.getSystemService(Context.WIFI_SERVICE) as WifiManager
            multicastLock = wifiManager.createMulticastLock("VisualLabMulticastLock").apply {
                setReferenceCounted(false)
                acquire()
            }
        } catch (_: Throwable) {}

        senderService = NdiSenderService("Visual Lab (Android)")
        renderer = GlRenderer(senderService)

        // Start NDI if default enabled
        if (currentParams.ndiActive) {
            senderService?.start()
        }

        setContent {
            VisualLabTheme {
                VisualLabApp(
                    params = currentParams,
                    onParamsChange = { newParams ->
                        if (newParams.outputResolution != currentParams.outputResolution) {
                            renderer.setResolution(newParams.outputResolution)
                        }
                        currentParams = newParams
                        renderer.params = newParams
                    },
                    senderService = senderService,
                    renderer = renderer,
                    onPickImage = {
                        pickVisualMediaLauncher.launch(
                            PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly)
                        )
                    },
                    onRemoveImage = {
                        currentParams = currentParams.copy(
                            imageName = null,
                            hasImage = false
                        )
                        renderer.params = currentParams
                        renderer.clearImage()
                    }
                )
            }
        }
    }

    private fun hideSystemBars() {
        val windowInsetsController = WindowCompat.getInsetsController(window, window.decorView)
        windowInsetsController.systemBarsBehavior =
            WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
        windowInsetsController.hide(WindowInsetsCompat.Type.systemBars())
    }

    private fun processPickedImage(uri: Uri) {
        val fileName = getFileNameFromUri(uri) ?: "Imagen de la galería"
        val bitmap = loadAndScaleBitmap(uri) ?: return

        currentParams = currentParams.copy(
            imageName = fileName,
            hasImage = true,
            activeSection = NavSection.PIXEL_ART
        )
        renderer.params = currentParams
        renderer.setImage(bitmap)
    }

    private fun getFileNameFromUri(uri: Uri): String? {
        var name: String? = null
        contentResolver.query(uri, null, null, null, null)?.use { cursor ->
            val nameIndex = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME)
            if (nameIndex != -1 && cursor.moveToFirst()) {
                name = cursor.getString(nameIndex)
            }
        }
        return name
    }

    private fun loadAndScaleBitmap(uri: Uri): Bitmap? {
        return try {
            val bitmap = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
                val source = ImageDecoder.createSource(contentResolver, uri)
                ImageDecoder.decodeBitmap(source) { decoder, _, _ ->
                    decoder.allocator = ImageDecoder.ALLOCATOR_SOFTWARE
                }
            } else {
                contentResolver.openInputStream(uri)?.use { stream ->
                    BitmapFactory.decodeStream(stream)
                }
            } ?: return null

            scaleBitmapDown(bitmap, 2048)
        } catch (_: Throwable) {
            null
        }
    }

    private fun scaleBitmapDown(bitmap: Bitmap, maxDimension: Int): Bitmap {
        val w = bitmap.width
        val h = bitmap.height
        if (w <= maxDimension && h <= maxDimension) {
            return bitmap
        }
        val aspect = w.toFloat() / h.toFloat()
        val targetW: Int
        val targetH: Int
        if (w > h) {
            targetW = maxDimension
            targetH = (maxDimension / aspect).toInt()
        } else {
            targetH = maxDimension
            targetW = (maxDimension * aspect).toInt()
        }
        val scaled = Bitmap.createScaledBitmap(bitmap, targetW, targetH, true)
        if (scaled != bitmap) {
            bitmap.recycle()
        }
        return scaled
    }

    override fun onDestroy() {
        super.onDestroy()
        senderService?.stop()
        try {
            if (multicastLock?.isHeld == true) {
                multicastLock?.release()
            }
        } catch (_: Throwable) {}
    }
}
