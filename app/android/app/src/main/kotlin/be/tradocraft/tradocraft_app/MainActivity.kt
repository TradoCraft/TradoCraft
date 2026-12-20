package be.tradocraft.tradocraft_app

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.os.Build
import io.flutter.embedding.android.FlutterActivity
import io.flutter.embedding.engine.FlutterEngine
import io.flutter.plugin.common.EventChannel
import io.flutter.plugin.common.MethodChannel

/**
 * Passes scans of Android handhelds that send them as broadcast intents (Zebra DataWedge,
 * Honeywell and similar) to the app's scan stream (ADR 0124). The app says which intent action
 * and which extras hold the code (`configure`); every scan is one event on `scans`.
 */
class MainActivity : FlutterActivity() {
    private var action: String = "be.tradocraft.SCAN"
    private var extras: List<String> = listOf(
        "com.symbol.datawedge.data_string",
        "com.honeywell.decode.intent.extra.DATA_STRING",
        "data",
    )
    private var sink: EventChannel.EventSink? = null
    private var receiver: BroadcastReceiver? = null

    override fun configureFlutterEngine(flutterEngine: FlutterEngine) {
        super.configureFlutterEngine(flutterEngine)
        val messenger = flutterEngine.dartExecutor.binaryMessenger
        MethodChannel(messenger, "be.tradocraft/scanner").setMethodCallHandler { call, result ->
            when (call.method) {
                "configure" -> {
                    call.argument<String>("action")?.takeIf { it.isNotBlank() }?.let { action = it }
                    call.argument<List<String>>("extras")?.takeIf { it.isNotEmpty() }?.let { extras = it }
                    if (sink != null) register()
                    result.success(null)
                }
                else -> result.notImplemented()
            }
        }
        EventChannel(messenger, "be.tradocraft/scanner/scans").setStreamHandler(
            object : EventChannel.StreamHandler {
                override fun onListen(arguments: Any?, events: EventChannel.EventSink?) {
                    sink = events
                    register()
                }

                override fun onCancel(arguments: Any?) {
                    unregister()
                    sink = null
                }
            },
        )
    }

    private fun register() {
        unregister()
        val r = object : BroadcastReceiver() {
            override fun onReceive(context: Context?, intent: Intent?) {
                val code = intent?.let { i -> extras.firstNotNullOfOrNull { i.getStringExtra(it) } }
                if (!code.isNullOrEmpty()) sink?.success(code)
            }
        }
        val filter = IntentFilter(action).apply { addCategory(Intent.CATEGORY_DEFAULT) }
        // The scanner service is another app: its broadcasts must be allowed in.
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            registerReceiver(r, filter, Context.RECEIVER_EXPORTED)
        } else {
            @Suppress("UnspecifiedRegisterReceiverFlag")
            registerReceiver(r, filter)
        }
        receiver = r
    }

    private fun unregister() {
        receiver?.let { unregisterReceiver(it) }
        receiver = null
    }

    override fun onDestroy() {
        unregister()
        super.onDestroy()
    }
}
