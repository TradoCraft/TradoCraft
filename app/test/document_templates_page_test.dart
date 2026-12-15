import 'dart:convert';
import 'dart:typed_data';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/features/admin/document_templates_page.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';
import 'package:tradocraft_app/shared/csv_transfer.dart';

import 'fake_http.dart';

const _shipped = '#let d = json("data.json")\n// shipped';
const _own = '#let d = json("data.json")\n// ACME';
const _pdf = [0x25, 0x50, 0x44, 0x46, 0x2d, 0xe2, 0xe3, 0xcf, 0xd3, 0xff, 0x00];

/// A server that keeps the company's own source of the quotation template.
class _Server {
  String? own;

  late final http = FakeHttp({
    'GET /api/v1/document-templates': (_) => [
      {'name': 'delivery_note', 'custom': false},
      {
        'name': 'quotation',
        'custom': own != null,
        if (own != null) 'updated_at': '2027-03-09T10:00:00Z',
      },
    ],
    'GET /api/v1/document-templates/quotation': (_) => _quotation(),
    'GET /api/v1/document-templates/delivery_note': (_) => {
      'name': 'delivery_note',
      'custom': false,
      'source': '// delivery',
    },
    'PUT /api/v1/document-templates/quotation': (body) {
      own = (body as Map)['source'] as String;
      return _quotation();
    },
    'DELETE /api/v1/document-templates/quotation': (_) {
      own = null;
      return null;
    },
  });

  Map<String, Object?> _quotation() => {
    'name': 'quotation',
    'custom': own != null,
    'source': own ?? _shipped,
  };
}

/// What the app saved: file name and text, and file name and bytes.
final _saved = <String, String>{};
final _savedBytes = <String, List<int>>{};

Future<void> _pump(
  WidgetTester tester,
  _Server server, {
  List<int>? file,
  Object? pickError,
  ValueNotifier<bool>? shown,
}) async {
  _saved.clear();
  _savedBytes.clear();
  tester.view.physicalSize = const Size(1400, 2400);
  tester.view.devicePixelRatio = 1;
  addTearDown(tester.view.reset);
  await tester.pumpWidget(
    ProviderScope(
      overrides: [
        dioProvider.overrideWithValue(fakeDio(server.http)),
        typstPickerProvider.overrideWithValue(() async {
          if (pickError != null) throw pickError;
          return file == null
              ? null
              : (name: 'quotation.typ', bytes: Uint8List.fromList(file));
        }),
        csvSaverProvider.overrideWithValue((filename, bytes) async {
          _saved[filename] = utf8.decode(bytes, allowMalformed: true);
          _savedBytes[filename] = List.of(bytes);
          return true;
        }),
      ],
      child: MaterialApp(
        locale: const Locale('en'),
        localizationsDelegates: [
          AppLocalizations.delegate,
          ...GlobalMaterialLocalizations.delegates,
        ],
        supportedLocales: AppLocalizations.supportedLocales,
        home: Scaffold(
          body: ValueListenableBuilder(
            valueListenable: shown ?? ValueNotifier(true),
            builder: (context, show, _) =>
                show ? const DocumentTemplatesPage() : const SizedBox(),
          ),
        ),
      ),
    ),
  );
  await tester.pumpAndSettle();
}

Future<void> _tap(WidgetTester tester, String key) async {
  await tester.tap(find.byKey(ValueKey(key)));
  await tester.pumpAndSettle();
}

String _text(WidgetTester tester, String key) =>
    tester.widget<Text>(find.byKey(ValueKey(key))).data!;

bool _enabled(WidgetTester tester, String key) =>
    tester.widget<ButtonStyleButton>(find.byKey(ValueKey(key))).onPressed !=
    null;

void main() {
  testWidgets('the list says whose template is in use', (tester) async {
    final server = _Server()..own = _own;
    await _pump(tester, server);
    expect(
      find.descendant(
        of: find.byKey(const ValueKey('template-delivery_note')),
        matching: find.text('Shipped template'),
      ),
      findsOneWidget,
    );
    expect(
      find.descendant(
        of: find.byKey(const ValueKey('template-quotation')),
        matching: find.textContaining('Own template, changed'),
      ),
      findsOneWidget,
    );
    expect(find.byKey(const ValueKey('template-source')), findsNothing);
  });

  testWidgets('a changed shipped template is saved as the own one', (
    tester,
  ) async {
    final server = _Server();
    await _pump(tester, server);
    await _tap(tester, 'template-open-quotation');
    expect(_text(tester, 'template-title'), 'Quotation');
    expect(_text(tester, 'template-origin'), contains('shipped template.'));
    expect(_enabled(tester, 'template-save'), isFalse);
    expect(find.byKey(const ValueKey('template-reset')), findsNothing);

    await tester.enterText(find.byKey(const ValueKey('template-source')), _own);
    await tester.pumpAndSettle();
    expect(_text(tester, 'template-origin'), contains('not saved'));
    await _tap(tester, 'template-save');

    expect(server.own, _own);
    expect(_text(tester, 'template-origin'), contains("company's own"));
    expect(_enabled(tester, 'template-save'), isFalse);
    expect(find.byKey(const ValueKey('template-reset')), findsOneWidget);
    expect(find.textContaining('Own template, changed'), findsOneWidget);
  });

  testWidgets('an empty template is not sent', (tester) async {
    final server = _Server();
    await _pump(tester, server);
    await _tap(tester, 'template-open-quotation');
    await tester.enterText(find.byKey(const ValueKey('template-source')), '  ');
    await tester.pumpAndSettle();
    await _tap(tester, 'template-save');
    expect(_text(tester, 'template-error'), 'The template is empty.');
    expect(
      server.http.requests,
      isNot(contains('PUT /api/v1/document-templates/quotation')),
    );
  });

  testWidgets('what the server refuses is shown and the text is kept', (
    tester,
  ) async {
    final server = _Server();
    server.http.routes['PUT /api/v1/document-templates/quotation'] = (_) =>
        const FakeStatus(422, {
          'error': 'validation',
          'message': 'a document template can be up to 256 KiB',
        });
    await _pump(tester, server);
    await _tap(tester, 'template-open-quotation');
    await tester.enterText(find.byKey(const ValueKey('template-source')), _own);
    await tester.pumpAndSettle();
    await _tap(tester, 'template-save');
    expect(_text(tester, 'template-error'), contains('256 KiB'));
    expect(find.text(_own), findsOneWidget);
    expect(_enabled(tester, 'template-save'), isTrue);
  });

  testWidgets('giving the own template up returns to the shipped one', (
    tester,
  ) async {
    final server = _Server()..own = _own;
    await _pump(tester, server);
    await _tap(tester, 'template-open-quotation');
    await _tap(tester, 'template-reset');
    expect(server.own, _own, reason: 'asked first');
    await _tap(tester, 'template-reset-confirm');
    expect(server.own, isNull);
    expect(find.text(_shipped), findsOneWidget);
    expect(_text(tester, 'template-origin'), contains('shipped template.'));
    expect(find.byKey(const ValueKey('template-reset')), findsNothing);
  });

  testWidgets('a file fills the editor and the text can be downloaded', (
    tester,
  ) async {
    final server = _Server();
    await _pump(tester, server, file: utf8.encode(_own));
    await _tap(tester, 'template-open-quotation');
    await _tap(tester, 'template-file');
    expect(find.text(_own), findsOneWidget);
    expect(server.own, isNull, reason: 'a chosen file is not saved yet');
    await _tap(tester, 'template-download');
    expect(_saved, {'quotation.typ': _own});
    await _tap(tester, 'template-undo');
    expect(find.text(_shipped), findsOneWidget);
  });

  testWidgets('a preview is made of the text in the editor, not saved', (
    tester,
  ) async {
    final server = _Server();
    server.http.routes['POST /api/v1/document-templates/quotation/preview'] = (
      _,
    ) => Uint8List.fromList(_pdf);
    await _pump(tester, server);
    await _tap(tester, 'template-open-quotation');
    await tester.enterText(find.byKey(const ValueKey('template-source')), _own);
    await tester.pumpAndSettle();
    await _tap(tester, 'template-preview');

    const key = 'POST /api/v1/document-templates/quotation/preview';
    expect(server.http.bodies[key], {'source': _own});
    expect(server.http.queries[server.http.requests.indexOf(key)], {
      'language': 'en',
    });
    // A PDF is not text: the bytes arrive as they were sent.
    expect(_savedBytes, {'quotation-preview.pdf': _pdf});
    expect(server.own, isNull);
    expect(find.textContaining('Nothing was stored'), findsOneWidget);
    expect(_enabled(tester, 'template-save'), isTrue);
  });

  testWidgets('a mistake found by the preview is shown', (tester) async {
    final server = _Server();
    server.http.routes['POST /api/v1/document-templates/quotation/preview'] =
        (_) => const FakeStatus(422, {
          'error': 'validation',
          'message': 'The template has a mistake. Typst says: error: unclosed delimiter',
        });
    await _pump(tester, server);
    await _tap(tester, 'template-open-quotation');
    await _tap(tester, 'template-preview');
    expect(_text(tester, 'template-error'), contains('unclosed delimiter'));
    expect(_saved, isEmpty);
  });

  testWidgets('a file that is not text is refused', (tester) async {
    final server = _Server();
    await _pump(tester, server, file: [0xff, 0xfe, 0x00]);
    await _tap(tester, 'template-open-quotation');
    await _tap(tester, 'template-file');
    expect(_text(tester, 'template-error'), contains('not plain text'));
    expect(find.text(_shipped), findsOneWidget);
  });

  testWidgets('unsaved changes are not lost without asking', (tester) async {
    final server = _Server();
    await _pump(tester, server);
    await _tap(tester, 'template-open-quotation');
    await tester.enterText(find.byKey(const ValueKey('template-source')), _own);
    await tester.pumpAndSettle();

    await _tap(tester, 'template-open-delivery_note');
    expect(find.text('Discard changes?'), findsOneWidget);
    await tester.tap(find.text('Keep editing'));
    await tester.pumpAndSettle();
    expect(_text(tester, 'template-title'), 'Quotation');
    expect(find.text(_own), findsOneWidget);

    await _tap(tester, 'template-open-delivery_note');
    await _tap(tester, 'template-discard');
    expect(_text(tester, 'template-title'), 'Delivery note');
    expect(find.text('// delivery'), findsOneWidget);
  });

  testWidgets(
    'a file that cannot be read is told, and the editor is free again',
    (tester) async {
      final server = _Server();
      await _pump(tester, server, pickError: StateError('picker failed'));
      await _tap(tester, 'template-open-quotation');
      await _tap(tester, 'template-file');
      expect(find.byKey(const ValueKey('template-error')), findsOneWidget);
      expect(find.text(_shipped), findsOneWidget);
      expect(_enabled(tester, 'template-file'), isTrue);
    },
  );

  testWidgets('changes are still there after leaving the section', (
    tester,
  ) async {
    final server = _Server();
    final shown = ValueNotifier(true);
    await _pump(tester, server, shown: shown);
    await _tap(tester, 'template-open-quotation');
    await tester.enterText(find.byKey(const ValueKey('template-source')), _own);
    await tester.pumpAndSettle();

    shown.value = false;
    await tester.pumpAndSettle();
    shown.value = true;
    await tester.pumpAndSettle();
    expect(_text(tester, 'template-title'), 'Quotation');
    expect(find.text(_own), findsOneWidget);
    expect(_enabled(tester, 'template-save'), isTrue);

    // Undone changes are not brought back.
    await _tap(tester, 'template-undo');
    shown.value = false;
    await tester.pumpAndSettle();
    shown.value = true;
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('template-title')), findsNothing);
  });

  testWidgets('a draft whose restore failed is not lost on the next open', (
    tester,
  ) async {
    final server = _Server();
    final shown = ValueNotifier(true);
    await _pump(tester, server, shown: shown);
    await _tap(tester, 'template-open-quotation');
    await tester.enterText(find.byKey(const ValueKey('template-source')), _own);
    await tester.pumpAndSettle();
    shown.value = false;
    await tester.pumpAndSettle();

    const get = 'GET /api/v1/document-templates/quotation';
    final working = server.http.routes[get]!;
    server.http.routes[get] = (_) => const FakeStatus(503, {
      'error': 'unavailable',
      'message': 'Try again later.',
    });
    shown.value = true;
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('template-title')), findsNothing);

    // Another template is not opened over the kept changes without asking.
    await _tap(tester, 'template-open-delivery_note');
    expect(find.text('Discard changes?'), findsOneWidget);
    await tester.tap(find.text('Keep editing'));
    await tester.pumpAndSettle();

    server.http.routes[get] = working;
    await _tap(tester, 'template-open-quotation');
    expect(find.text(_own), findsOneWidget);
    expect(_enabled(tester, 'template-save'), isTrue);
  });
}
