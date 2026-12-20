import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/features/products/product_barcodes_editor.dart';
import 'package:tradocraft_app/api/generated/export.dart';
import 'package:tradocraft_app/l10n/l10n.dart';
import 'package:tradocraft_app/shared/scan/gtin.dart';
import 'package:tradocraft_app/shared/scan/label_printing.dart';
import 'package:tradocraft_app/shared/scan/scan_service.dart';
import 'package:tradocraft_app/shared/scan/scan_widgets.dart';

Duration ms(int n) => Duration(milliseconds: n);

KeyDownEvent _char(String c, int at) => KeyDownEvent(
  physicalKey: PhysicalKeyboardKey.keyA,
  logicalKey: LogicalKeyboardKey(c.codeUnitAt(0)),
  character: c,
  timeStamp: ms(at),
);

KeyDownEvent _enter(int at) => KeyDownEvent(
  physicalKey: PhysicalKeyboardKey.enter,
  logicalKey: LogicalKeyboardKey.enter,
  character: '\n',
  timeStamp: ms(at),
);

void main() {
  TestWidgetsFlutterBinding.ensureInitialized();

  group('WedgeDetector', () {
    test('a fast burst ended by Enter is a scan', () {
      final d = WedgeDetector();
      var t = 1000;
      for (final c in '5412345678908'.split('')) {
        d.character(c, ms(t += 8));
      }
      expect(d.terminate(ms(t + 10)), '5412345678908');
      expect(d.pending, '');
    });

    test('typing by hand is never a scan', () {
      final d = WedgeDetector();
      var t = 0;
      for (final c in 'ABCDEF'.split('')) {
        d.character(c, ms(t += 180));
      }
      expect(d.terminate(ms(t + 150)), isNull);
    });

    test('a pause starts over, so only the fast tail counts', () {
      final d = WedgeDetector(minLength: 4);
      d.character('x', ms(0));
      d.character('y', ms(500));
      for (final (i, c) in 'WH1-A'.split('').indexed) {
        d.character(c, ms(1000 + i * 10));
      }
      expect(d.terminate(ms(1050)), 'WH1-A');
    });

    test('too short, or a late terminator, is no scan', () {
      final d = WedgeDetector(minLength: 4);
      d.character('A', ms(0));
      d.character('B', ms(5));
      expect(d.terminate(ms(10)), isNull);
      for (final (i, c) in 'ABCDE'.split('').indexed) {
        d.character(c, ms(100 + i * 5));
      }
      expect(d.terminate(ms(400)), isNull);
    });

    test(
      'the separator character of the scanner becomes the GS1 separator',
      () {
        final d = WedgeDetector(separatorChar: '|');
        var t = 0;
        for (final c in '0105412345678908|10L1'.split('')) {
          d.character(c, ms(t += 5));
        }
        expect(d.terminate(ms(t + 5)), '0105412345678908${gs1Separator}10L1');
      },
    );
  });

  group('ScanService', () {
    test(
      'the newest handler receives the scans, the stream all of them',
      () async {
        final s = ScanService();
        final page = <String>[], dialog = <String>[], stream = <ScanEvent>[];
        final sub = s.scans.listen(stream.add);
        final offPage = s.register((e) => page.add(e.code));
        s.add(' A1 \r\n', ScanSource.typed);
        final offDialog = s.register((e) => dialog.add(e.code));
        s.add('B2', ScanSource.camera);
        offDialog();
        s.add('C3', ScanSource.intent);
        offPage();
        s.add('D4', ScanSource.keyboard);
        s.add('  ', ScanSource.keyboard);
        await Future<void>.delayed(Duration.zero);
        expect(page, ['A1', 'C3']);
        expect(dialog, ['B2']);
        expect(stream.map((e) => e.code), ['A1', 'B2', 'C3', 'D4']);
        expect(stream.map((e) => e.source), [
          ScanSource.typed,
          ScanSource.camera,
          ScanSource.intent,
          ScanSource.keyboard,
        ]);
        await sub.cancel();
        s.dispose();
      },
    );

    test('key events outside a text field make a keyboard scan', () {
      final s = ScanService()..focusInTextField = () => false;
      final got = <ScanEvent>[];
      s.register(got.add);
      var t = 0;
      for (final c in '15412345678905'.split('')) {
        expect(s.handleKeyEvent(_char(c, t += 6)), isFalse);
      }
      expect(
        s.handleKeyEvent(_enter(t + 6)),
        isTrue,
        reason: 'Enter is used up',
      );
      expect(got.single.code, '15412345678905');
      expect(got.single.source, ScanSource.keyboard);
      // Enter after slow typing is left to the app.
      expect(s.handleKeyEvent(_char('a', 1000)), isFalse);
      expect(s.handleKeyEvent(_enter(1500)), isFalse);
      expect(got, hasLength(1));
      s.dispose();
    });

    test('in a text field the keys are typed, not scanned', () {
      final s = ScanService()..focusInTextField = () => true;
      final got = <ScanEvent>[];
      s.register(got.add);
      var t = 0;
      for (final c in 'WH1-MAIN'.split('')) {
        s.handleKeyEvent(_char(c, t += 5));
      }
      expect(s.handleKeyEvent(_enter(t + 5)), isFalse);
      expect(got, isEmpty);
      s.dispose();
    });
  });

  group('GTIN check digits', () {
    test('known codes', () {
      expect(expectedCheckDigit('5412345678908'), isNull);
      expect(expectedCheckDigit('4006381333931'), isNull);
      expect(expectedCheckDigit('96385074'), isNull);
      expect(expectedCheckDigit('036000291452'), isNull);
      expect(expectedCheckDigit('10614141000415'), isNull);
      expect(expectedCheckDigit('5412345678901'), 8);
      expect(expectedCheckDigit('PUMP-05'), isNull);
      expect(expectedCheckDigit('123456789'), isNull);
      expect(gtinKind('036000291452'), 'UPC-A');
      expect(gtin14('5412345678908'), '05412345678908');
      expect(gtin14('ABC'), isNull);
    });
  });

  testWidgets(
    'the barcode editor adds scanned and typed codes and refuses wrong ones',
    (tester) async {
      var barcodes = <ProductBarcode>[];
      final scans = ScanService();
      await tester.pumpWidget(
        ProviderScope(
          overrides: [scanServiceProvider.overrideWithValue(scans)],
          child: MaterialApp(
            localizationsDelegates: AppLocalizations.localizationsDelegates,
            supportedLocales: AppLocalizations.supportedLocales,
            home: Scaffold(
              body: StatefulBuilder(
                builder: (context, setState) => ProductBarcodesEditor(
                  barcodes: barcodes,
                  unit: 'pcs',
                  onChanged: (b) => setState(() => barcodes = b),
                ),
              ),
            ),
          ),
        ),
      );
      // A scan from any source, while the editor is shown.
      scans.add('5412345678908', ScanSource.intent);
      await tester.pump();
      expect(barcodes.map((b) => b.code), ['5412345678908']);
      expect(find.text('5412345678908'), findsOneWidget);
      // The same GTIN written as GTIN-14 is refused.
      scans.add('05412345678908', ScanSource.camera);
      await tester.pump();
      expect(barcodes, hasLength(1));
      expect(find.textContaining('already a barcode'), findsOneWidget);
      // Typed with a wrong check digit.
      await tester.enterText(
        find.byKey(const ValueKey('barcode-add')),
        '4006381333932',
      );
      await tester.testTextInput.receiveAction(TextInputAction.done);
      await tester.pump();
      expect(find.textContaining('should be 1'), findsOneWidget);
      expect(barcodes, hasLength(1));
      // An internal code.
      await tester.enterText(
        find.byKey(const ValueKey('barcode-add')),
        'FRAME-INT',
      );
      await tester.testTextInput.receiveAction(TextInputAction.done);
      await tester.pump();
      expect(barcodes.map((b) => b.code), ['5412345678908', 'FRAME-INT']);
    },
  );

  testWidgets(
    'a scan field hands what it gets to the scan stream and empties',
    (tester) async {
      final scans = ScanService();
      final got = <ScanEvent>[];
      scans.register(got.add);
      await tester.pumpWidget(
        ProviderScope(
          overrides: [scanServiceProvider.overrideWithValue(scans)],
          child: MaterialApp(
            localizationsDelegates: AppLocalizations.localizationsDelegates,
            supportedLocales: AppLocalizations.supportedLocales,
            home: const Scaffold(body: ScanField()),
          ),
        ),
      );
      final field = find.byKey(const ValueKey('scan-field'));
      await tester.enterText(field, 'WH1-MAIN');
      await tester.testTextInput.receiveAction(TextInputAction.done);
      await tester.pump();
      expect(got.single.code, 'WH1-MAIN');
      expect(tester.widget<TextField>(field).controller!.text, isEmpty);
      // Tests run as Android: the camera button is there.
      expect(find.byKey(const ValueKey('scan-camera')), findsOneWidget);
    },
  );

  testWidgets('a desktop has no camera button', (tester) async {
    debugDefaultTargetPlatformOverride = TargetPlatform.linux;
    try {
      await tester.pumpWidget(
        ProviderScope(
          overrides: [scanServiceProvider.overrideWithValue(ScanService())],
          child: MaterialApp(
            localizationsDelegates: AppLocalizations.localizationsDelegates,
            supportedLocales: AppLocalizations.supportedLocales,
            home: const Scaffold(body: ScanField()),
          ),
        ),
      );
      expect(find.byKey(const ValueKey('scan-field')), findsOneWidget);
      expect(find.byKey(const ValueKey('scan-camera')), findsNothing);
    } finally {
      debugDefaultTargetPlatformOverride = null;
    }
  });

  test('label requests hold at most 1000 labels each', () {
    final items = [
      for (var i = 0; i < 5; i++) (kind: 'location', id: '$i', copies: 300),
    ];
    final batches = labelBatches(items);
    expect(batches.map((b) => b.length), [3, 2]);
    expect(labelBatches(items.take(3).toList()), hasLength(1));
  });

  test('a handler registering again keeps its place before later ones', () {
    final s = ScanService();
    final got = <String>[];
    final pageOrder = s.nextOrder();
    var offPage = s.register((e) => got.add('page'), order: pageOrder);
    s.register((e) => got.add('dialog'));
    // The page is covered and uncovered (a route over it): it registers again.
    offPage();
    offPage = s.register((e) => got.add('page'), order: pageOrder);
    s.add('X', ScanSource.typed);
    expect(got, ['dialog']);
    s.dispose();
  });
}
