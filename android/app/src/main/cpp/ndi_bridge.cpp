#include <jni.h>
#include <Processing.NDI.Lib.h>
#include <cstring>
#include <vector>

static NDIlib_send_instance_t g_send = nullptr;
static std::vector<uint8_t> g_flipped;

extern "C" JNIEXPORT jboolean JNICALL
Java_com_visuallab_app_ndi_NdiBridge_nativeStart(JNIEnv* env, jobject, jstring jname) {
    if (g_send) return JNI_TRUE;
    if (!NDIlib_initialize()) return JNI_FALSE;
    const char* name = env->GetStringUTFChars(jname, nullptr);
    if (!name) return JNI_FALSE;
    NDIlib_send_create_t desc = {};
    desc.p_ndi_name = name;
    desc.p_groups = nullptr;
    desc.clock_video = false;
    desc.clock_audio = false;
    g_send = NDIlib_send_create(&desc);
    env->ReleaseStringUTFChars(jname, name);
    return g_send ? JNI_TRUE : JNI_FALSE;
}

extern "C" JNIEXPORT jboolean JNICALL
Java_com_visuallab_app_ndi_NdiBridge_nativeSendFrame(
        JNIEnv* env, jobject, jobject jbuffer, jint width, jint height) {
    if (!g_send) return JNI_FALSE;
    auto* src = static_cast<uint8_t*>(env->GetDirectBufferAddress(jbuffer));
    if (!src) return JNI_FALSE;
    const size_t w = static_cast<size_t>(width);
    const size_t h = static_cast<size_t>(height);
    const size_t row = w * 4;
    g_flipped.resize(row * h);
    // glReadPixels entrega las filas de abajo arriba: invertir para NDI.
    for (size_t y = 0; y < h; ++y) {
        std::memcpy(g_flipped.data() + y * row, src + (h - 1 - y) * row, row);
    }
    NDIlib_video_frame_v2_t frame = {};
    frame.xres = width;
    frame.yres = height;
    frame.FourCC = NDIlib_FourCC_video_type_RGBA;
    frame.frame_rate_N = 30;
    frame.frame_rate_D = 1;
    frame.picture_aspect_ratio = static_cast<float>(width) / static_cast<float>(height);
    frame.frame_format_type = NDIlib_frame_format_type_progressive;
    frame.timecode = NDIlib_send_timecode_synthesize;
    frame.p_data = g_flipped.data();
    frame.line_stride_in_bytes = static_cast<int>(row);
    frame.p_metadata = nullptr;
    frame.timestamp = 0;
    NDIlib_send_send_video_v2(g_send, &frame);
    return JNI_TRUE;
}

extern "C" JNIEXPORT void JNICALL
Java_com_visuallab_app_ndi_NdiBridge_nativeStop(JNIEnv*, jobject) {
    if (g_send) {
        NDIlib_send_destroy(g_send);
        g_send = nullptr;
        NDIlib_destroy();
    }
}

extern "C" JNIEXPORT jint JNICALL
Java_com_visuallab_app_ndi_NdiBridge_nativeConnections(JNIEnv*, jobject) {
    return g_send ? static_cast<jint>(NDIlib_send_get_no_connections(g_send, 0)) : 0;
}
