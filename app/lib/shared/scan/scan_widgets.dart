/// The shared scan widgets (ADR 0125): the camera button and page, the scan field, a listener
/// that gives a screen its scans, and the sound and vibration of a scan.
library;

import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:flutter/scheduler.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';
import 'package:mobile_scanner/mobile_scanner.dart';

import '../../l10n/l10n.dart';
import '../app_icons.dart';
import 'scan_service.dart';
import '../../features/tutorial/targets.dart';

/// Whether this device scans with its camera (phones and tablets).
bool get cameraScanAvailable =>
    !kIsWeb &&
    (defaultTargetPlatform == TargetPlatform.android ||
        defaultTargetPlatform == TargetPlatform.iOS);

/// The sound and vibration of a scan: short for a good one, an alert for one that does not fit.
abstract final class ScanFeedback {
  static Future<void> ok() async {
    await SystemSound.play(SystemSoundType.click);
    await HapticFeedback.mediumImpact();
  }

  static Future<void> error() async {
    await SystemSound.play(SystemSoundType.alert);
    await HapticFeedback.heavyImpact();
    await HapticFeedback.vibrate();
  }
}

/// Opens the camera until it reads a code; the code, or null when closed.
Future<String?> scanWithCamera(BuildContext context) => Navigator.of(context)
    .push<String>(
      MaterialPageRoute(
        fullscreenDialog: true,
        builder: (_) => const CameraScanPage(),
      ),
    );

/// The camera, full screen, with a frame to aim at.
class CameraScanPage extends StatefulWidget {
  const CameraScanPage({super.key});

  @override
  State<CameraScanPage> createState() => _CameraScanPageState();
}

class _CameraScanPageState extends State<CameraScanPage> {
  final _controller = MobileScannerController(
    detectionSpeed: DetectionSpeed.noDuplicates,
  );
  bool _done = false;

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    return Scaffold(
      appBar: AppBar(
        title: Text(l.scanWithCamera),
        actions: [
          IconButton(
            tooltip: l.scanTorch,
            icon: const Icon(Icons.flashlight_on_outlined),
            onPressed: _controller.toggleTorch,
          ),
        ],
      ),
      body: Stack(
        children: [
          MobileScanner(
            controller: _controller,
            onDetect: (capture) {
              if (_done) return;
              final code = capture.barcodes
                  .map((b) => b.rawValue)
                  .whereType<String>()
                  .where((c) => c.isNotEmpty)
                  .firstOrNull;
              if (code == null) return;
              _done = true;
              Navigator.of(context).pop(code);
            },
            errorBuilder: (context, error) => Center(
              child: Padding(
                padding: const EdgeInsets.all(24),
                child: Text(
                  l.scanCameraUnavailable(
                    error.errorDetails?.message ?? error.errorCode.name,
                  ),
                  textAlign: TextAlign.center,
                ),
              ),
            ),
          ),
          Center(
            child: Container(
              width: 260,
              height: 160,
              decoration: BoxDecoration(
                border: Border.all(color: Colors.white, width: 2),
                borderRadius: BorderRadius.circular(12),
              ),
            ),
          ),
        ],
      ),
    );
  }
}

/// The camera button: reads a code and passes it to the scan stream. Shown only where there is
/// a camera to scan with.
class ScanButton extends ConsumerWidget {
  const ScanButton({super.key});

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    if (!cameraScanAvailable) return const SizedBox.shrink();
    return IconButton(
      key: const ValueKey('scan-camera'),
      tooltip: context.l10n.scanWithCamera,
      icon: const Icon(AppIcons.qrCodeScanner),
      onPressed: () async {
        final service = ref.read(scanServiceProvider);
        final code = await scanWithCamera(context);
        if (code == null) return;
        // The screen under the camera takes scans again once it is back in view (next frame).
        await SchedulerBinding.instance.endOfFrame;
        service.add(code, ScanSource.camera);
      },
    );
  }
}

/// Gives the widget below it the scans while it is shown, before any page under it.
class ScanListener extends ConsumerStatefulWidget {
  const ScanListener({super.key, required this.onScan, required this.child});

  final void Function(ScanEvent event) onScan;
  final Widget child;

  @override
  ConsumerState<ScanListener> createState() => _ScanListenerState();
}

class _ScanListenerState extends ConsumerState<ScanListener> {
  VoidCallback? _unregister;

  /// Its place among the handlers, kept when it registers again.
  late final int _order = ref.read(scanServiceProvider).nextOrder();

  /// Receives scans only while visible: a workspace tab in the background, or a page under
  /// another page, has its tickers off and leaves the scans to the one in front. Becoming
  /// visible again registers in its old place: after the screens opened before it, before the
  /// dialogs opened on it.
  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    final visible = TickerMode.valuesOf(context).enabled;
    if (visible && _unregister == null) {
      _unregister = ref
          .read(scanServiceProvider)
          .register((e) => widget.onScan(e), order: _order);
    } else if (!visible && _unregister != null) {
      _unregister!();
      _unregister = null;
    }
  }

  @override
  void dispose() {
    _unregister?.call();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => widget.child;
}

/// A field to scan into: a scanner in keyboard mode types into it, or a person types a code, and
/// Enter hands it to the scan stream; the camera button scans where there is a camera. The field
/// is emptied after each scan. [message] shows what the last scan did, [error] why it did not fit.
class ScanField extends ConsumerStatefulWidget {
  const ScanField({
    super.key,
    this.label,
    this.message,
    this.error,
    this.autofocus = false,
  });

  final String? label;
  final String? message;
  final String? error;
  final bool autofocus;

  @override
  ConsumerState<ScanField> createState() => _ScanFieldState();
}

class _ScanFieldState extends ConsumerState<ScanField> {
  final _controller = TextEditingController();
  final _focus = FocusNode();

  @override
  void dispose() {
    _controller.dispose();
    _focus.dispose();
    super.dispose();
  }

  void _submit() {
    // A scanner that types another character for the GS1 separator (the setting) gets it back.
    final sep = ref.read(scanServiceProvider).settings.separatorChar;
    var text = _controller.text;
    if (sep.isNotEmpty) text = text.replaceAll(sep, gs1Separator);
    _controller.clear();
    if (text.trim().isEmpty) return;
    ref.read(scanServiceProvider).add(text, ScanSource.typed);
    _focus.requestFocus();
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    return Focus(
      // A scanner ended by Tab submits too, instead of leaving the field.
      onKeyEvent: (node, event) {
        if (event is KeyDownEvent &&
            event.logicalKey == LogicalKeyboardKey.tab &&
            _controller.text.isNotEmpty) {
          _submit();
          return KeyEventResult.handled;
        }
        return KeyEventResult.ignored;
      },
      child: TutorialTarget(
        id: 'scan-field',
        child: TextField(
          key: const ValueKey('scan-field'),
          controller: _controller,
          focusNode: _focus,
          autofocus: widget.autofocus,
          // Keeps the text input for the next scan. After "done" Flutter starts it again, and in a
          // browser with the accessibility tree on (a screen reader) the next scans are then lost.
          textInputAction: kIsWeb
              ? TextInputAction.unspecified
              : TextInputAction.done,
          onEditingComplete: kIsWeb ? () {} : null,
          onSubmitted: (_) => _submit(),
          decoration: InputDecoration(
            labelText: widget.label ?? l.scanFieldLabel,
            hintText: l.scanFieldHint,
            prefixIcon: const Icon(AppIcons.barcode),
            suffixIcon: const ScanButton(),
            helperText: widget.error == null ? widget.message : null,
            errorText: widget.error,
            errorMaxLines: 3,
            helperMaxLines: 2,
          ),
        ),
      ),
    );
  }
}

/// The scanner settings of this device.
Future<void> showScanSettingsDialog(BuildContext context, WidgetRef ref) =>
    showDialog<void>(
      context: context,
      builder: (_) => const _ScanSettingsDialog(),
    );

class _ScanSettingsDialog extends ConsumerStatefulWidget {
  const _ScanSettingsDialog();

  @override
  ConsumerState<_ScanSettingsDialog> createState() =>
      _ScanSettingsDialogState();
}

class _ScanSettingsDialogState extends ConsumerState<_ScanSettingsDialog> {
  late final ScanSettings _s = ref.read(scanServiceProvider).settings;
  bool _saving = false;
  late final _gap = TextEditingController(text: '${_s.maxGapMs}');
  late final _min = TextEditingController(text: '${_s.minLength}');
  late final _sep = TextEditingController(text: _s.separatorChar);
  late final _action = TextEditingController(text: _s.intentAction);
  late final _extras = TextEditingController(text: _s.intentExtra);

  @override
  void dispose() {
    for (final c in [_gap, _min, _sep, _action, _extras]) {
      c.dispose();
    }
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    const gap = SizedBox(height: 12);
    final android = !kIsWeb && defaultTargetPlatform == TargetPlatform.android;
    return AlertDialog(
      title: Text(l.scanSettings),
      content: SizedBox(
        width: 440,
        child: SingleChildScrollView(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Text(l.scanSettingsHelp),
              gap,
              TextField(
                controller: _gap,
                keyboardType: TextInputType.number,
                decoration: InputDecoration(labelText: l.scanSettingsMaxGap),
              ),
              gap,
              TextField(
                controller: _min,
                keyboardType: TextInputType.number,
                decoration: InputDecoration(labelText: l.scanSettingsMinLength),
              ),
              gap,
              TextField(
                controller: _sep,
                maxLength: 1,
                decoration: InputDecoration(labelText: l.scanSettingsSeparator),
              ),
              if (android) ...[
                gap,
                TextField(
                  controller: _action,
                  decoration: InputDecoration(
                    labelText: l.scanSettingsIntentAction,
                  ),
                ),
                gap,
                TextField(
                  controller: _extras,
                  decoration: InputDecoration(
                    labelText: l.scanSettingsIntentExtras,
                  ),
                ),
              ],
            ],
          ),
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(context),
          child: Text(l.cancel),
        ),
        FilledButton(
          onPressed: _saving
              ? null
              : () async {
                  setState(() => _saving = true);
                  final next = _s.copyWith(
                    maxGapMs: int.tryParse(_gap.text.trim())?.clamp(5, 1000),
                    minLength: int.tryParse(_min.text.trim())?.clamp(1, 50),
                    separatorChar: _sep.text,
                    intentAction: _action.text.trim().isEmpty
                        ? ScanSettings.defaultIntentAction
                        : _action.text.trim(),
                    intentExtra: _extras.text.trim().isEmpty
                        ? ScanSettings.defaultIntentExtra
                        : _extras.text.trim(),
                  );
                  try {
                    await ref.read(scanServiceProvider).configure(next);
                  } finally {
                    if (mounted) setState(() => _saving = false);
                  }
                  // Closes this dialog only, not a route opened over it meanwhile.
                  if (mounted &&
                      ModalRoute.of(this.context)?.isCurrent == true) {
                    Navigator.of(this.context).pop();
                  }
                },
          child: Text(l.save),
        ),
      ],
    );
  }
}

/// A short-lived message of a scan for a screen's state: what it did or why it did not fit.
class ScanMessage {
  const ScanMessage.ok(this.text) : error = false;
  const ScanMessage.error(this.text) : error = true;
  final String text;
  final bool error;

  /// Plays the feedback that goes with it.
  ScanMessage play() {
    unawaited(error ? ScanFeedback.error() : ScanFeedback.ok());
    return this;
  }
}
