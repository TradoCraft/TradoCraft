/// Scanning (ADR 0124): every source of scans feeds one [ScanService], and screens take scans from
/// it without knowing where they came from.
///
/// Sources:
/// * the camera of a phone or tablet (`mobile_scanner`, see `scan_widgets.dart`);
/// * a keyboard-wedge scanner (USB, Bluetooth, an Android handheld in keyboard mode): a burst of
///   characters faster than a person types, ended by Enter or Tab, while no text field has the
///   focus ([WedgeDetector]). In a text field the scan is typed like any keyboard input; a
///   `ScanField` hands what it receives to the service itself;
/// * an Android handheld that sends scans as broadcast intents (Zebra DataWedge, Honeywell): a
///   platform channel passes them on, whatever has the focus.
library;

import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:shared_preferences/shared_preferences.dart';

/// The group separator of GS1 codes (FNC1 in the symbol).
const gs1Separator = '\u001d';

/// Where a scan came from. Screens should not depend on it; it is there for logs and tests.
enum ScanSource { camera, keyboard, intent, typed }

/// One scanned code.
@immutable
class ScanEvent {
  const ScanEvent(this.code, this.source);

  /// The code as the scanner read it, without the line end a scanner adds. GS1 codes keep their
  /// group separators.
  final String code;
  final ScanSource source;

  @override
  String toString() =>
      'ScanEvent($source, ${code.replaceAll(gs1Separator, '<GS>')})';
}

/// How scanners on this device behave. Kept per device.
@immutable
class ScanSettings {
  const ScanSettings({
    this.maxGapMs = 50,
    this.minLength = 4,
    this.separatorChar = '',
    this.intentAction = defaultIntentAction,
    this.intentExtra = defaultIntentExtra,
  });

  /// The intent action of DataWedge's default profile as TradoCraft documents it.
  static const defaultIntentAction = 'be.tradocraft.SCAN';

  /// The extras that hold the scanned data: DataWedge's, then Honeywell's.
  static const defaultIntentExtra =
      'com.symbol.datawedge.data_string,com.honeywell.decode.intent.extra.DATA_STRING,data';

  /// A keyboard-wedge scan: at most this many milliseconds between two characters.
  final int maxGapMs;

  /// A keyboard-wedge scan: at least this many characters.
  final int minLength;

  /// A character the scanner sends instead of the GS1 group separator (which a keyboard cannot
  /// type); empty when it sends Ctrl+] or the separator itself.
  final String separatorChar;

  /// The broadcast intent action of an Android handheld.
  final String intentAction;

  /// The intent extras that may hold the code, separated by commas; the first one present counts.
  final String intentExtra;

  ScanSettings copyWith({
    int? maxGapMs,
    int? minLength,
    String? separatorChar,
    String? intentAction,
    String? intentExtra,
  }) => ScanSettings(
    maxGapMs: maxGapMs ?? this.maxGapMs,
    minLength: minLength ?? this.minLength,
    separatorChar: separatorChar ?? this.separatorChar,
    intentAction: intentAction ?? this.intentAction,
    intentExtra: intentExtra ?? this.intentExtra,
  );

  static const _prefix = 'scan.';

  static Future<ScanSettings> load() async {
    final p = await SharedPreferences.getInstance();
    const d = ScanSettings();
    return ScanSettings(
      maxGapMs: p.getInt('${_prefix}max_gap_ms') ?? d.maxGapMs,
      minLength: p.getInt('${_prefix}min_length') ?? d.minLength,
      separatorChar: p.getString('${_prefix}separator_char') ?? d.separatorChar,
      intentAction: p.getString('${_prefix}intent_action') ?? d.intentAction,
      intentExtra: p.getString('${_prefix}intent_extra') ?? d.intentExtra,
    );
  }

  Future<void> save() async {
    final p = await SharedPreferences.getInstance();
    await p.setInt('${_prefix}max_gap_ms', maxGapMs);
    await p.setInt('${_prefix}min_length', minLength);
    await p.setString('${_prefix}separator_char', separatorChar);
    await p.setString('${_prefix}intent_action', intentAction);
    await p.setString('${_prefix}intent_extra', intentExtra);
  }
}

/// Recognises keyboard-wedge scans in a row of key presses: characters that follow each other
/// within [maxGap], at least [minLength] of them, ended by a terminator within [maxGap] of the
/// last one. Slower typing starts over at every character, so a person typing never makes a
/// scan.
class WedgeDetector {
  WedgeDetector({
    this.maxGap = const Duration(milliseconds: 50),
    this.minLength = 4,
    this.separatorChar = '',
  });

  Duration maxGap;
  int minLength;

  /// A character read as the GS1 group separator; empty for none.
  String separatorChar;

  final _buffer = StringBuffer();
  Duration? _last;

  /// The characters of the burst so far.
  String get pending => _buffer.toString();

  /// One character typed at [time] (a key event's time stamp).
  void character(String c, Duration time) {
    final last = _last;
    if (last != null && time - last > maxGap) _buffer.clear();
    _buffer.write(
      separatorChar.isNotEmpty && c == separatorChar ? gs1Separator : c,
    );
    _last = time;
  }

  /// Enter or Tab at [time]: the scanned code when the burst was one, else null. Either way the
  /// burst ends.
  String? terminate(Duration time) {
    final code = _buffer.toString();
    final last = _last;
    reset();
    if (last == null || time - last > maxGap) return null;
    return code.length >= minLength ? code : null;
  }

  void reset() {
    _buffer.clear();
    _last = null;
  }
}

/// Receives scans while it is the newest registered handler (see [ScanService.register]).
typedef ScanHandler = void Function(ScanEvent event);

/// The one stream of scans of the app.
class ScanService {
  ScanService({ScanSettings settings = const ScanSettings()})
    : _settings = settings,
      _wedge = WedgeDetector(
        maxGap: Duration(milliseconds: settings.maxGapMs),
        minLength: settings.minLength,
        separatorChar: settings.separatorChar,
      );

  static const _channel = MethodChannel('be.tradocraft/scanner');
  static const _events = EventChannel('be.tradocraft/scanner/scans');

  final _controller = StreamController<ScanEvent>.broadcast();
  final WedgeDetector _wedge;

  /// The registered handlers by their order (see [register]); the last one receives the scans.
  final List<({int order, ScanHandler handler})> _handlers = [];
  int _lastOrder = 0;
  ScanSettings _settings;
  bool _keyboard = false;
  StreamSubscription<dynamic>? _intents;

  /// Every scan, from every source.
  Stream<ScanEvent> get scans => _controller.stream;

  ScanSettings get settings => _settings;

  /// Passes a scan on: to the stream, and to the newest handler (the screen or dialog on top).
  void add(String code, ScanSource source) {
    final clean = code.replaceAll(RegExp(r'^[\r\n ]+|[\r\n ]+$'), '');
    if (clean.isEmpty) return;
    final event = ScanEvent(clean, source);
    _controller.add(event);
    if (_handlers.isNotEmpty) _handlers.last.handler(event);
  }

  /// Makes [handler] receive the scans until the returned function is called. The newest handler
  /// alone receives them, so a dialog takes the scans from the page under it.
  ///
  /// [order] (from [nextOrder]) keeps a handler's place when it registers again, so a page that
  /// comes back into view after a route over it closes does not take the scans from a dialog
  /// opened on it later. Without it the handler is the newest.
  VoidCallback register(ScanHandler handler, {int? order}) {
    final entry = (order: order ?? nextOrder(), handler: handler);
    final at = _handlers.indexWhere((h) => h.order > entry.order);
    _handlers.insert(at < 0 ? _handlers.length : at, entry);
    return () => _handlers.remove(entry);
  }

  /// A place after every handler registered so far.
  int nextOrder() => ++_lastOrder;

  /// Applies new settings (and keeps them on this device when [persist]).
  Future<void> configure(ScanSettings settings, {bool persist = true}) async {
    _settings = settings;
    _wedge
      ..maxGap = Duration(milliseconds: settings.maxGapMs)
      ..minLength = settings.minLength
      ..separatorChar = settings.separatorChar;
    if (persist) await settings.save();
    await _configureIntents();
  }

  /// Starts listening to the hardware keyboard for wedge scans.
  void listenToKeyboard() {
    if (_keyboard) return;
    _keyboard = true;
    HardwareKeyboard.instance.addHandler(handleKeyEvent);
  }

  /// Whether the focus is in a text field, where a scan is typed like other input.
  @visibleForTesting
  bool Function() focusInTextField = _focusInTextField;

  static bool _focusInTextField() {
    final context = FocusManager.instance.primaryFocus?.context;
    if (context == null) return false;
    return context.widget is EditableText ||
        context.findAncestorStateOfType<EditableTextState>() != null;
  }

  /// A key event of the hardware keyboard; true when it ended a scan (and is used up).
  @visibleForTesting
  bool handleKeyEvent(KeyEvent event) {
    if (event is KeyUpEvent) return false;
    if (focusInTextField()) {
      _wedge.reset();
      return false;
    }
    final key = event.logicalKey;
    if (key == LogicalKeyboardKey.enter ||
        key == LogicalKeyboardKey.numpadEnter ||
        key == LogicalKeyboardKey.tab) {
      final code = _wedge.terminate(event.timeStamp);
      if (code == null) return false;
      add(code, ScanSource.keyboard);
      return true;
    }
    final ctrl = HardwareKeyboard.instance.isControlPressed;
    if (ctrl && key == LogicalKeyboardKey.bracketRight) {
      _wedge.character(gs1Separator, event.timeStamp);
      return false;
    }
    final c = event.character;
    if (c != null &&
        c.isNotEmpty &&
        (c == gs1Separator || c.codeUnitAt(0) >= 0x20)) {
      _wedge.character(c, event.timeStamp);
    }
    return false;
  }

  /// Starts listening to broadcast intents of an Android handheld.
  Future<void> listenToIntents() async {
    if (kIsWeb || defaultTargetPlatform != TargetPlatform.android) return;
    if (_intents != null) return;
    await _configureIntents();
    _intents = _events.receiveBroadcastStream().listen((data) {
      if (data is String) add(data, ScanSource.intent);
    }, onError: (Object _) {});
  }

  Future<void> _configureIntents() async {
    if (kIsWeb || defaultTargetPlatform != TargetPlatform.android) return;
    try {
      await _channel.invokeMethod<void>('configure', {
        'action': _settings.intentAction,
        'extras': _settings.intentExtra
            .split(',')
            .map((e) => e.trim())
            .where((e) => e.isNotEmpty)
            .toList(),
      });
    } on MissingPluginException {
      // An Android build without the scanner channel (tests): no intents.
    } on PlatformException {
      // A receiver that cannot be registered leaves the other sources working.
    }
  }

  void dispose() {
    if (_keyboard) HardwareKeyboard.instance.removeHandler(handleKeyEvent);
    _intents?.cancel();
    _controller.close();
  }
}

/// The scan service of the app: listening to the keyboard and to intents from the first use.
final scanServiceProvider = Provider<ScanService>((ref) {
  final service = ScanService()
    ..listenToKeyboard()
    ..listenToIntents();
  ScanSettings.load().then(
    (s) => service.configure(s, persist: false),
    onError: (Object _) {},
  );
  ref.onDispose(service.dispose);
  return service;
});
