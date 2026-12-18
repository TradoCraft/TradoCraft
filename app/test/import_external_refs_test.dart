import 'dart:async';
import 'dart:typed_data';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/features/admin/admin_page.dart';
import 'package:tradocraft_app/features/admin/imports/mapping_logic.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';
import 'package:tradocraft_app/shared/csv_transfer.dart';
import 'package:tradocraft_app/shared/external_refs_section.dart';

import 'fake_http.dart';

/// External references (ADR 0103): the reserved fields and the match choice in the columns step,
/// and the references section of a record.

Map<String, Object?> entityJson({bool refs = true}) => {
  'audit_entity': 'customer',
  'file_stem': 'customers',
  'key': 'customers',
  'key_column': 'code',
  'key_columns': ['code'],
  'required_any': [],
  'external_refs': refs,
  'columns': [
    {'kind': 'code', 'name': 'code', 'required': true, 'per_language': false},
    {'kind': 'text', 'name': 'name', 'required': true, 'per_language': false},
  ],
};

Map<String, Object?> jobJson() => {
  'id': 'j1',
  'status': 'done',
  'dry_run': true,
  'entity': 'customers',
  'filename': 'klanten.xlsx',
  'format': 'xlsx',
  'sheet': 'Sheet1',
  'created': 1,
  'updated': 0,
  'unchanged': 0,
  'error_count': 0,
  'errors': [],
  'processed_rows': 1,
  'total_rows': 1,
  'created_at': '2026-11-10T09:30:00Z',
};

Map<String, Object?> savedJson(String matchOn) => {
  'id': 'm1',
  'name': 'Old system',
  'entity': 'customers',
  'columns': [
    {'column': 'code', 'field': 'code'},
    {'column': 'name', 'field': 'name'},
    {'column': 'Old id', 'field': 'external_id'},
    {'value': 'legacy', 'field': 'external_source'},
  ],
  'match_on': matchOn,
  'created_at': '2026-11-01T10:00:00Z',
  'updated_at': '2026-11-01T10:00:00Z',
};

FakeHttp server({bool refs = true, List<Object?> saved = const []}) =>
    FakeHttp({
      'GET /api/v1/me': (_) => meJson(['imports.admin']),
      'GET /api/v1/imports/entities': (_) => [entityJson(refs: refs)],
      'POST /api/v1/imports/files': (_) => {
        'id': 'f1',
        'filename': 'klanten.xlsx',
        'format': 'xlsx',
        'sheets': ['Sheet1'],
        'size_bytes': 2048,
      },
      'GET /api/v1/imports/files/f1/preview': (_) => {
        'columns': ['code', 'name', 'Old id'],
        'format': 'xlsx',
        'header_row': 1,
        'row_count': 1,
        'rows': [
          ['C1', 'Acme', 'X-1'],
        ],
        'sheet': 'Sheet1',
        'sheets': ['Sheet1'],
      },
      'GET /api/v1/imports/mappings': (_) => saved,
      'POST /api/v1/imports/jobs': (_) => jobJson(),
    });

final _xlsx = (
  name: 'klanten.xlsx',
  bytes: Uint8List.fromList([0x50, 0x4B, 0x03, 0x04, 0xE9, 0xFF]),
);

Widget app(FakeHttp http, Widget home) => ProviderScope(
  overrides: [
    dioProvider.overrideWithValue(fakeDio(http)),
    importFilePickerProvider.overrideWithValue(() async => _xlsx),
  ],
  child: MaterialApp(
    locale: const Locale('en'),
    localizationsDelegates: [
      AppLocalizations.delegate,
      ...GlobalMaterialLocalizations.delegates,
    ],
    supportedLocales: AppLocalizations.supportedLocales,
    home: Scaffold(body: home),
  ),
);

Future<void> toColumns(WidgetTester tester, FakeHttp http) async {
  tester.view.physicalSize = const Size(1000, 3600);
  tester.view.devicePixelRatio = 1;
  addTearDown(tester.view.reset);
  await tester.pumpWidget(app(http, const AdminPage()));
  await tester.pumpAndSettle();
  await tester.tap(find.byKey(const ValueKey('imp-choose-file')));
  await tester.pumpAndSettle();
  await tester.tap(
    find.widgetWithText(DropdownButtonFormField<String>, 'What do you import?'),
  );
  await tester.pumpAndSettle();
  await tester.tap(find.text('Customers').last);
  await tester.pumpAndSettle();
}

Future<void> chooseField(WidgetTester tester, int i, String item) async {
  await tester.tap(find.byKey(ValueKey('imp-field-$i-null')));
  await tester.pumpAndSettle();
  await tester.tap(find.text(item).last);
  await tester.pumpAndSettle();
}

Future<void> addFixed(WidgetTester tester, String field, String value) async {
  await tester.tap(find.byKey(const ValueKey('imp-add-fixed')));
  await tester.pumpAndSettle();
  await tester.tap(find.byKey(const ValueKey('imp-fixed-field')));
  await tester.pumpAndSettle();
  await tester.tap(find.text(field).last);
  await tester.pumpAndSettle();
  await tester.enterText(find.byKey(const ValueKey('imp-fixed-value')), value);
  await tester.pumpAndSettle();
  await tester.tap(find.byKey(const ValueKey('imp-fixed-ok')));
  await tester.pumpAndSettle();
}

Finder checkButton() => find.byKey(const ValueKey('imp-run-check'));

Map<String, dynamic> jobBody(FakeHttp http) =>
    Map<String, dynamic>.from(http.bodies['POST /api/v1/imports/jobs'] as Map);

ExternalRef ref(String id, String source, String externalId) =>
    ExternalRef.fromJson({
      'id': id,
      'entity': 'products',
      'record_id': 'p1',
      'source': source,
      'external_id': externalId,
      'created_at': '2026-11-01T10:00:00Z',
    });

void main() {
  group('the columns step', () {
    testWidgets('an entity with references explains and offers the fields', (
      tester,
    ) async {
      final http = server();
      await toColumns(tester, http);
      expect(find.byKey(const ValueKey('imp-ext-refs-hint')), findsOneWidget);
      // No match choice until external_id is mapped.
      expect(find.byKey(const ValueKey('imp-match-on')), findsNothing);
      await tester.tap(find.byKey(const ValueKey('imp-field-2-null')));
      await tester.pumpAndSettle();
      expect(find.text('external_id'), findsWidgets);
      expect(find.text('external_source'), findsWidgets);
    });

    testWidgets('an entity without references does not', (tester) async {
      final http = server(refs: false);
      await toColumns(tester, http);
      expect(find.byKey(const ValueKey('imp-ext-refs-hint')), findsNothing);
      await tester.tap(find.byKey(const ValueKey('imp-field-2-null')));
      await tester.pumpAndSettle();
      expect(find.text('external_id'), findsNothing);
    });

    testWidgets('external_id needs a source; matching on it is sent', (
      tester,
    ) async {
      final http = server();
      await toColumns(tester, http);
      await chooseField(tester, 2, 'external_id');
      expect(
        find.textContaining('external_id needs external_source'),
        findsOneWidget,
      );
      expect(checkButton(), findsNothing);

      await addFixed(tester, 'external_source', 'legacy');
      expect(find.textContaining('needs external_source'), findsNothing);
      expect(find.byKey(const ValueKey('imp-match-on')), findsOneWidget);

      // By default rows are matched on the key: nothing extra is sent.
      await tester.tap(checkButton());
      await tester.pumpAndSettle();
      expect(jobBody(http).containsKey('match_on'), isFalse);
      expect(jobBody(http)['columns'], [
        {'column': 'code', 'field': 'code'},
        {'column': 'name', 'field': 'name'},
        {'column': 'Old id', 'field': 'external_id'},
        {'value': 'legacy', 'field': 'external_source'},
      ]);

      await tester.tap(find.byKey(const ValueKey('imp-match-on-external-id')));
      await tester.pumpAndSettle();
      await tester.tap(checkButton());
      await tester.pumpAndSettle();
      expect(jobBody(http)['match_on'], 'external_id');

      // Without external_id the choice goes away and is not sent.
      await tester.tap(find.byKey(const ValueKey('imp-field-2-external_id')));
      await tester.pumpAndSettle();
      await tester.tap(find.text('Ignore').last);
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey('imp-match-on')), findsNothing);
    });

    testWidgets('a saved mapping brings its match choice', (tester) async {
      final http = server(saved: [savedJson('external_id')]);
      await toColumns(tester, http);
      expect(find.byKey(const ValueKey('imp-match-on')), findsOneWidget);
      // The administration has tabs of its own, also a segmented button.
      final segmented = tester.widget<SegmentedButton<String>>(
        find.descendant(
          of: find.byKey(const ValueKey('imp-match-on')),
          matching: find.byType(SegmentedButton<String>),
        ),
      );
      expect(segmented.selected, {matchOnExternalId});
      await tester.tap(checkButton());
      await tester.pumpAndSettle();
      expect(jobBody(http)['match_on'], 'external_id');
    });
  });

  group('the references of a record', () {
    FakeHttp refsServer(List<Object?> Function() list) => FakeHttp({
      'GET /api/v1/me': (_) => meJson(['products.read', 'products.write']),
      'GET /api/v1/external-refs': (_) => list(),
      'DELETE /api/v1/external-refs/r1': (_) => null,
    });

    Map<String, Object?> refJson(String id, String externalId) => {
      'id': id,
      'entity': 'products',
      'record_id': 'p1',
      'source': 'legacy',
      'external_id': externalId,
      'created_at': '2026-11-01T10:00:00Z',
    };

    Widget section({required bool canWrite}) => ExternalRefsSection(
      entity: 'products',
      recordId: 'p1',
      canWrite: canWrite,
    );

    testWidgets('nothing is shown without references', (tester) async {
      final http = refsServer(() => []);
      await tester.pumpWidget(app(http, section(canWrite: true)));
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey('ext-refs')), findsNothing);
      expect(http.queries.last, {'entity': 'products', 'record_id': 'p1'});
    });

    testWidgets('read-only users see the references without remove', (
      tester,
    ) async {
      final http = refsServer(
        () => [refJson('r1', 'X-1'), refJson('r2', 'X-2')],
      );
      await tester.pumpWidget(app(http, section(canWrite: false)));
      await tester.pumpAndSettle();
      expect(find.text('External references'), findsOneWidget);
      expect(find.text('legacy: X-1'), findsOneWidget);
      expect(find.text('legacy: X-2'), findsOneWidget);
      expect(find.byTooltip('Remove reference X-1'), findsNothing);
    });

    testWidgets('a reference is removed after confirmation', (tester) async {
      var list = [refJson('r1', 'X-1'), refJson('r2', 'X-2')];
      final http = refsServer(() => list);
      await tester.pumpWidget(app(http, section(canWrite: true)));
      await tester.pumpAndSettle();

      // Declining removes nothing.
      await tester.tap(find.byTooltip('Remove reference X-1'));
      await tester.pumpAndSettle();
      expect(
        find.textContaining('Remove the reference X-1 (legacy)?'),
        findsOneWidget,
      );
      await tester.tap(find.text('Cancel'));
      await tester.pumpAndSettle();
      expect(http.requests, isNot(contains('DELETE /api/v1/external-refs/r1')));

      await tester.tap(find.byTooltip('Remove reference X-1'));
      await tester.pumpAndSettle();
      list = [refJson('r2', 'X-2')];
      await tester.tap(find.byKey(const ValueKey('ext-ref-delete-confirm')));
      await tester.pumpAndSettle();
      expect(http.requests, contains('DELETE /api/v1/external-refs/r1'));
      expect(find.text('Reference removed'), findsOneWidget);
      expect(find.text('legacy: X-1'), findsNothing);
      expect(find.text('legacy: X-2'), findsOneWidget);
    });
  });

  testWidgets('a removal that ends after the section is gone does no harm', (
    tester,
  ) async {
    final gate = Completer<void>();
    final http = FakeHttp({
      'GET /api/v1/me': (_) => meJson(['products.read', 'products.write']),
      'GET /api/v1/external-refs': (_) => [
        {
          'id': 'r1',
          'entity': 'products',
          'record_id': 'p1',
          'source': 'legacy',
          'external_id': 'X-1',
          'created_at': '2026-11-01T10:00:00Z',
        },
      ],
      'DELETE /api/v1/external-refs/r1': (_) async {
        await gate.future;
        return null;
      },
    });
    final shown = ValueNotifier(true);
    addTearDown(shown.dispose);
    await tester.pumpWidget(
      app(
        http,
        ValueListenableBuilder<bool>(
          valueListenable: shown,
          builder: (_, show, _) => show
              ? const ExternalRefsSection(
                  entity: 'products',
                  recordId: 'p1',
                  canWrite: true,
                )
              : const SizedBox.shrink(),
        ),
      ),
    );
    await tester.pumpAndSettle();
    await tester.tap(find.byTooltip('Remove reference X-1'));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('ext-ref-delete-confirm')));
    await tester.pump();
    // The record is left while the removal is under way.
    shown.value = false;
    await tester.pump();
    gate.complete();
    await tester.pumpAndSettle();
    expect(http.requests, contains('DELETE /api/v1/external-refs/r1'));
    expect(tester.takeException(), isNull);
  });

  group('rules', () {
    final withRefs = ImportDescription.fromJson(entityJson());
    final without = ImportDescription.fromJson(entityJson(refs: false));

    test('the reserved fields belong to entities that keep references', () {
      expect(keepsExternalRefs(withRefs), isTrue);
      expect(keepsExternalRefs(without), isFalse);
      expect(
        columnFieldOptions(withRefs, 'Old id'),
        containsAll([externalIdField, externalSourceField]),
      );
      expect(
        columnFieldOptions(without, 'Old id'),
        isNot(contains(externalIdField)),
      );
      expect(isEntityField(withRefs, externalSourceField), isTrue);
      expect(isEntityField(without, externalSourceField), isFalse);
      expect(
        fixableColumns(withRefs).map((c) => c.name),
        contains(externalSourceField),
      );
      // A file column named like a reserved field is paired with it.
      expect(sameNameFields(['code', 'external_id'], withRefs), [
        'code',
        externalIdField,
      ]);
      // An older server leaves the flag out.
      final old = ImportDescription.fromJson(
        {...entityJson()}..remove('external_refs'),
      );
      expect(keepsExternalRefs(old), isFalse);
    });

    test('external_id without a source blocks the mapping', () {
      final c = checkMapping(['code', 'name', externalIdField], withRefs);
      expect(c.externalSourceMissing, isTrue);
      expect(c.blocked, isTrue);
      final fixed = checkMapping(
        ['code', 'name', externalIdField],
        withRefs,
        fixed: {externalSourceField: 'legacy'},
      );
      expect(fixed.externalSourceMissing, isFalse);
      expect(fixed.blocked, isFalse);
      // The reserved fields are not entity columns left unmapped.
      expect(fixed.unmapped, isEmpty);
    });

    test('matching on external ids counts only while external_id is given', () {
      expect(
        effectiveMatchOn(matchOnExternalId, ['code', externalIdField]),
        matchOnExternalId,
      );
      expect(
        effectiveMatchOn(
          matchOnExternalId,
          ['code'],
          fixed: {externalIdField: 'X-1'},
        ),
        matchOnExternalId,
      );
      expect(effectiveMatchOn(matchOnExternalId, ['code']), matchOnKey);
      expect(effectiveMatchOn(matchOnKey, [externalIdField]), matchOnKey);
      expect(matchOnValue(matchOnKey), isNull);
      expect(matchOnValue(matchOnExternalId), MatchOn.externalId);
      expect(
        matchOnOf(ImportMapping.fromJson(savedJson('external_id'))),
        matchOnExternalId,
      );
      expect(matchOnOf(ImportMapping.fromJson(savedJson('key'))), matchOnKey);
      final old = ImportMapping.fromJson(
        {...savedJson('key')}..remove('match_on'),
      );
      expect(matchOnOf(old), matchOnKey);
    });

    test('an entity that allows it needs no key matched on external ids', () {
      final optional = ImportDescription.fromJson({
        ...entityJson(),
        'key_optional_with_external_id': true,
      });
      final fields = ['name', externalIdField, externalSourceField];
      // Matched on the key, the key is needed whatever the entity says.
      final onKey = checkMapping(fields, optional);
      expect(onKey.missingKeys, ['code']);
      expect(onKey.blocked, isTrue);
      final byRef = checkMapping(fields, optional, matchOn: matchOnExternalId);
      expect(onKey.unmappedRequired, contains('code'));
      expect(byRef.unmappedRequired, isEmpty);
      expect(byRef.missingKeys, isEmpty);
      expect(byRef.blocked, isFalse);
      // An entity without the opt-in (or an older server) still needs it.
      expect(keyOptionalWithExternalId(optional), isTrue);
      expect(keyOptionalWithExternalId(withRefs), isFalse);
      final plain = checkMapping(fields, withRefs, matchOn: matchOnExternalId);
      expect(plain.missingKeys, ['code']);
    });

    test('the match choice is part of what a check was run for', () {
      String sig(String matchOn) => runSignature(
        fileId: 'f1',
        entity: 'customers',
        sheet: null,
        columns: null,
        matchOn: matchOn,
      );
      expect(sig(matchOnKey), isNot(sig(matchOnExternalId)));
      // The default keeps the signature of before.
      expect(
        sig(matchOnKey),
        runSignature(
          fileId: 'f1',
          entity: 'customers',
          sheet: null,
          columns: null,
        ),
      );
    });

    test('a reference reads as source and id', () {
      expect(externalRefLabel(ref('r1', 'legacy', 'X-1')), 'legacy: X-1');
    });
  });
}
