import 'dart:async';

import 'package:dio/dio.dart';
import 'package:flutter/services.dart';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/features/admin/admin_page.dart';
import 'package:tradocraft_app/features/admin/imports/import_wizard.dart';
import 'package:tradocraft_app/features/admin/imports/mapping_logic.dart';
import 'package:tradocraft_app/features/admin/imports/new_field_dialogs.dart';
import 'package:tradocraft_app/features/admin/imports/new_field_logic.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';
import 'package:tradocraft_app/shared/csv_transfer.dart';

import 'fake_http.dart';

/// The helpers of the column step: language members named anywhere in a header, fields
/// suggested by the parts of a header, and additional fields created from unpaired columns.

Map<String, Object?> productsJson() => {
  'audit_entity': 'product',
  'file_stem': 'products',
  'key': 'products',
  'key_column': 'code',
  'key_columns': ['code'],
  'required_any': [],
  'custom_fields': 'product',
  'external_refs': true,
  'columns': [
    {'kind': 'code', 'name': 'code', 'required': true, 'per_language': false},
    {
      'kind': 'text',
      'name': 'product_type',
      'required': false,
      'per_language': false,
    },
    {'kind': 'text', 'name': 'name', 'required': false, 'per_language': true},
    {
      'kind': 'text',
      'name': 'description',
      'required': false,
      'per_language': true,
    },
  ],
};

ImportDescription products() => ImportDescription.fromJson(productsJson());

CustomFieldDefinition def(String key, {bool active = true}) =>
    CustomFieldDefinition.fromJson({
      'id': 'id-$key',
      'entity': 'product',
      'key': key,
      'labels': {'en': 'Label $key'},
      'kind': 'text',
      'options': [],
      'sort_order': 0,
      'active': active,
    });

ColumnValue cv(String value, [int rows = 1]) =>
    ColumnValue(value: value, rows: rows);

void main() {
  group('header parts and language members', () {
    final name = products().columns[2];
    final description = products().columns[3];

    test('a header is split on everything but letters and digits', () {
      expect(nameParts(' ITEM_NAME_EN__x '), ['item', 'name', 'en', 'x']);
      expect(nameParts('Legacy Colour (old)'), ['legacy', 'colour', 'old']);
      expect(nameParts('__'), isEmpty);
    });

    test('a language part anywhere names the member', () {
      expect(familyMembersNamed(name, 'item_name_en__x'), ['name_en']);
      expect(familyMembersNamed(name, 'ITEM_NAME_EN_OLD'), ['name_en']);
      // As before: an exact member, and a language at the end with another prefix.
      expect(familyMembersNamed(name, 'Name_FR'), ['name_fr']);
      expect(familyMembersNamed(name, 'title_fr'), ['name_fr']);
      expect(familyMembersNamed(description, 'title_fr'), ['description_fr']);
      // Neither the prefix nor a language at the end: nothing named.
      expect(familyMembersNamed(name, 'item_title_de__x'), isEmpty);
      // Not a language code.
      expect(familyMembersNamed(name, 'ITEM_NAME_XX_OLD'), isEmpty);
      // Two languages: both offered.
      expect(familyMembersNamed(name, 'item_name_en_de'), [
        'name_en',
        'name_de',
      ]);
    });

    test('only an unambiguous member is paired on its own', () {
      expect(familyAutoMember(name, 'ITEM_NAME_EN_OLD'), 'name_en');
      expect(familyAutoMember(description, 'ITEM_NAME_EN_OLD'), isNull);
      expect(familyAutoMember(name, 'item_name_en_de'), isNull);
      // A language at the end without the prefix is offered, not paired.
      expect(familyAutoMember(name, 'title_fr'), isNull);
      expect(familyAutoMember(name, 'name_fr'), 'name_fr');
    });

    test('the proposal by name pairs a member named by its parts once', () {
      final e = products();
      expect(
        sameNameFields([
          'code',
          'ITEM_NAME_EN_OLD',
          'item_description_de__x',
          'title_fr',
        ], e),
        ['code', 'name_en', 'description_de', null],
      );
      // Another column is named exactly like the member: it keeps it.
      expect(sameNameFields(['name_en', 'ITEM_NAME_EN_OLD'], e), [
        'name_en',
        null,
      ]);
      // Two columns name the same member: neither is paired.
      expect(sameNameFields(['ITEM_NAME_EN_OLD', 'ITEM_NAME_EN_NEW'], e), [
        null,
        null,
      ]);
      // A column that names two members still competes for each of them.
      expect(sameNameFields(['ITEM_NAME_EN_OLD', 'item_name_en_fr'], e), [
        null,
        null,
      ]);
      expect(sameNameFields(['ITEM_NAME_EN_OLD', 'item_name_fr_de'], e), [
        'name_en',
        null,
      ]);
      // A loose match of a plain field is never paired.
      expect(sameNameFields(['ITEM_PRODUCT_TYPE_OLD'], e), [null]);
    });

    test('every company language is offered, the named member first', () {
      final options = columnFieldOptions(
        products(),
        'ITEM_NAME_SP_OLD',
        languages: ['nl', 'es'],
      );
      expect(options, [
        'code',
        'product_type',
        'name_nl',
        'name_es',
        'description_nl',
        'description_es',
        'external_id',
        'external_source',
      ]);
      expect(
        columnFieldOptions(products(), 'ITEM_NAME_EN_OLD', languages: ['nl']),
        containsAllInOrder(['name_en', 'name_nl', 'description_nl']),
      );
      // A saved member of any company language is a field of the entity.
      expect(isEntityField(products(), 'name_es'), isTrue);
    });
  });

  group('suggestions', () {
    test('fields whose parts occur in the header, the longest first', () {
      final e = products();
      expect(fieldSuggestions(e, 'ITEM_PRODUCT_TYPE_OLD'), ['product_type']);
      expect(fieldSuggestions(e, 'ITEM_NAME_EN_OLD'), ['name_en']);
      expect(fieldSuggestions(e, 'OLD_EXTERNAL_ID_CODE'), [
        'external_id',
        'code',
      ]);
      expect(fieldSuggestions(e, 'LEGACY_COLOUR'), isEmpty);
      expect(
        fieldSuggestions(
          e,
          'ITEM_LEGACY_COLOUR',
          custom: [def('legacy_colour'), def('colour', active: false)],
        ),
        ['cf_legacy_colour'],
      );
    });
  });

  group('a new additional field', () {
    test('the key comes from the header and is unique', () {
      expect(proposeCustomKey('LEGACY_COLOUR', {}), 'legacy_colour');
      expect(proposeCustomKey(' item title (de) __x ', {}), 'item_title_de_x');
      expect(proposeCustomKey('2nd Price', {}), 'f_2nd_price');
      expect(proposeCustomKey('Legacy_Colour__c', {}), 'legacy_colour');
      expect(proposeCustomKey('Account__PR', {}), 'account');
      expect(proposeCustomKey('__c', {}), 'c');
      expect(proposeCustomKey('***', {}), 'field');
      expect(
        proposeCustomKey('LEGACY_COLOUR', {'legacy_colour', 'legacy_colour_2'}),
        'legacy_colour_3',
      );
      final long = proposeCustomKey('a' * 80, {'a' * 64});
      expect(long, '${'a' * 62}_2');
      expect(customKeyOk(long), isTrue);
    });

    test('the label is the header made readable', () {
      expect(proposeCustomLabel('LEGACY_COLOUR'), 'Legacy colour');
      expect(proposeCustomLabel('item_title_de__x'), 'Item title de x');
      expect(proposeCustomLabel('Legacy.Colour-Old'), 'Legacy Colour Old');
      expect(proposeCustomLabel('Legacy_Colour__c'), 'Legacy Colour');
      expect(nameParts('title_pricelist_de__C'), ['title', 'pricelist', 'de']);
      expect(sameNameFields(['name_fr__c', 'code__C'], products()), [
        'name_fr',
        'code',
      ]);
      // The header named exactly wins.
      expect(sameNameFields(['code__c', 'code'], products()), [null, 'code']);
    });

    test('the kind comes from the values', () {
      expect(
        proposeCustomKind([cv('Yes', 3), cv('no', 2)]).kind,
        CustomFieldKind.boolean,
      );
      expect(
        proposeCustomKind([cv('1'), cv('0')]).kind,
        CustomFieldKind.boolean,
      );
      expect(
        proposeCustomKind([cv('12.5'), cv('3'), cv('-4,25')]).kind,
        CustomFieldKind.number,
      );
      expect(
        proposeCustomKind([cv('2026-01-31'), cv('2025-12-01')]),
        const ProposedKind(CustomFieldKind.date),
      );
      expect(
        proposeCustomKind([cv('31/01/2026'), cv('01/12/2025')]),
        const ProposedKind(CustomFieldKind.date, dateFormat: 'DD/MM/YYYY'),
      );
      expect(
        proposeCustomKind([cv('red', 4), cv('blue', 2)]),
        const ProposedKind(CustomFieldKind.choice, options: ['red', 'blue']),
      );
      // Every value once: not a choice.
      expect(
        proposeCustomKind([cv('red'), cv('blue')]).kind,
        CustomFieldKind.text,
      );
      expect(
        proposeCustomKind([for (var i = 0; i < 21; i++) cv('v$i', 2)]).kind,
        CustomFieldKind.text,
      );
      expect(
        proposeCustomKind([cv('red', 4)], truncated: true).kind,
        CustomFieldKind.text,
      );
      expect(proposeCustomKind([]).kind, CustomFieldKind.text);
      // A value of several lines would be split into options: text instead.
      expect(
        proposeCustomKind([cv('red\nblue', 3), cv('green', 2)]).kind,
        CustomFieldKind.text,
      );
    });

    test('the body gives the label in one language', () {
      final body = newFieldInput(
        entity: 'product',
        key: 'legacy_colour',
        label: ' Legacy colour ',
        lang: 'en',
        kind: CustomFieldKind.choice,
        options: optionsFromText('red\n\n blue \nred'),
      ).toJson();
      expect(body['labels'], {'en': 'Legacy colour'});
      expect(
        [for (final o in body['options']! as List) (o as ChoiceOption).value],
        ['red', 'blue'],
      );
      expect(
        newFieldIssue(
          key: 'legacy_colour',
          label: 'x',
          kind: CustomFieldKind.text,
          options: const [],
          taken: {'legacy_colour'},
        ),
        NewFieldIssue.keyTaken,
      );
      expect(
        newFieldIssue(
          key: 'Bad',
          label: 'x',
          kind: CustomFieldKind.text,
          options: const [],
        ),
        NewFieldIssue.key,
      );
      expect(
        newFieldIssue(
          key: 'ok',
          label: 'x',
          kind: CustomFieldKind.choice,
          options: const [],
        ),
        NewFieldIssue.options,
      );
    });
  });

  group('a create whose answer was lost', () {
    CustomFieldDefinitionInput input() => newFieldInput(
      entity: 'product',
      key: 'legacy_colour',
      label: 'Legacy colour',
      lang: 'en',
      kind: CustomFieldKind.text,
    );
    DioException conflict() => DioException(
      requestOptions: RequestOptions(),
      response: Response(requestOptions: RequestOptions(), statusCode: 409),
    );

    test(
      'a taken key of the same kind is the definition already made',
      () async {
        final r = await createOrFindDefinition(
          input(),
          create: () => throw conflict(),
          list: () async => [def('other'), def('legacy_colour')],
        );
        expect(r.definition.key, 'legacy_colour');
        expect(r.existed, isTrue);
      },
    );

    test('else the conflict stands', () async {
      await expectLater(
        createOrFindDefinition(
          input(),
          create: () => throw conflict(),
          list: () async => [def('legacy_colour', active: false)],
        ),
        throwsA(isA<DioException>()),
      );
      await expectLater(
        createOrFindDefinition(
          input(),
          create: () => throw conflict(),
          list: () => throw StateError('offline'),
        ),
        throwsA(isA<DioException>()),
      );
    });
  });

  test('the Spanish summary agrees with the number created', () {
    final es = lookupAppLocalizations(const Locale('es'));
    expect(es.impNewFieldsDone(1, 0), '1 creado, 0 con error.');
    expect(es.impNewFieldsDone(2, 1), '2 creados, 1 con error.');
  });

  group('the column step', () {
    late FakeHttp http;
    final created = <Map<String, Object?>>[];

    FakeHttp server({
      List<String> permissions = const ['imports.admin', 'custom_fields.admin'],
      bool failSecond = false,
      bool lostAnswer = false,
      Future<void>? hold,
    }) {
      created.clear();
      return http = FakeHttp({
        'GET /api/v1/me': (_) => meJson(permissions),
        'GET /api/v1/imports/entities': (_) => [productsJson()],
        'POST /api/v1/imports/files': (_) => {
          'id': 'f1',
          'filename': 'items.csv',
          'format': 'csv',
          'sheets': [],
          'size_bytes': 100,
        },
        'GET /api/v1/imports/files/f1/preview': (_) => {
          'columns': [
            'code',
            'ITEM_PRODUCT_TYPE_OLD',
            'ITEM_NAME_SP_OLD',
            'LEGACY_COLOUR',
            'LEGACY_SINCE',
          ],
          'format': 'csv',
          'header_row': 1,
          'row_count': 2,
          'rows': [
            ['A1', 'x', 'Silla', 'red', '31/01/2026'],
            ['A2', 'y', 'Mesa', 'red', '01/12/2025'],
          ],
          'sheets': [],
        },
        'GET /api/v1/imports/mappings': (_) => [],
        'GET /api/v1/custom-field-definitions': (_) => [
          {
            'id': 'id-legacy_colour',
            'entity': 'product',
            'key': 'legacy_colour',
            'labels': {'en': 'Retired'},
            'kind': 'text',
            'options': [],
            'sort_order': 0,
            'active': false,
          },
          // Made by a create whose answer was lost.
          if (lostAnswer)
            for (final b in created)
              {
                'id': 'id-${b['key']}',
                'sort_order': 0,
                'active': true,
                'options': b['options'] ?? [],
                ...b,
              },
        ],
        'GET /api/v1/imports/files/f1/values': (_) {
          final column = http.queries.last['column'];
          return {
            'truncated': false,
            'values': column == 'LEGACY_SINCE'
                ? [
                    {'value': '31/01/2026', 'rows': 1},
                    {'value': '01/12/2025', 'rows': 1},
                  ]
                : [
                    {'value': 'red', 'rows': 2},
                  ],
          };
        },
        'DELETE /api/v1/custom-field-definitions/id-legacy_colour_2': (_) =>
            null,
        'POST /api/v1/custom-field-definitions': (body) async {
          if (hold != null) await hold;
          final b = Map<String, Object?>.from(body! as Map);
          created.add(b);
          if (lostAnswer) {
            return const FakeStatus(409, {
              'error': 'conflict',
              'message': 'key taken',
            });
          }
          if (failSecond && created.length == 2) {
            return const FakeStatus(409, {
              'error': 'conflict',
              'message': 'key taken',
            });
          }
          return {
            'id': 'id-${b['key']}',
            'sort_order': 0,
            'active': true,
            'options': b['options'] ?? [],
            ...b,
          };
        },
      });
    }

    Future<void> toColumns(WidgetTester tester, FakeHttp http) async {
      tester.view.physicalSize = const Size(1000, 3600);
      tester.view.devicePixelRatio = 1;
      addTearDown(tester.view.reset);
      await tester.pumpWidget(
        ProviderScope(
          overrides: [
            dioProvider.overrideWithValue(fakeDio(http)),
            importFilePickerProvider.overrideWithValue(
              () async => (
                name: 'items.csv',
                bytes: Uint8List.fromList('code\nA1\n'.codeUnits),
              ),
            ),
          ],
          child: MaterialApp(
            locale: const Locale('en'),
            localizationsDelegates: [
              AppLocalizations.delegate,
              ...GlobalMaterialLocalizations.delegates,
            ],
            supportedLocales: AppLocalizations.supportedLocales,
            home: const Scaffold(body: AdminPage(initialTab: 'import')),
          ),
        ),
      );
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey('imp-choose-file')));
      await tester.pumpAndSettle();
      await tester.tap(
        find.widgetWithText(
          DropdownButtonFormField<String>,
          'What do you import?',
        ),
      );
      await tester.pumpAndSettle();
      await tester.tap(find.text('Products').last);
      await tester.pumpAndSettle();
    }

    WizardState state(WidgetTester tester) =>
        ProviderScope.containerOf(tester.element(find.byType(AdminPage)))
            .read(importWizardProvider);

    testWidgets('suggested fields come first, then every language', (
      tester,
    ) async {
      await toColumns(tester, server());
      await tester.tap(find.byKey(const ValueKey('imp-field-1-null')));
      await tester.pumpAndSettle();
      final items = tester
          .widgetList<DropdownMenuItem<String>>(
            find.byWidgetPredicate(
              (w) =>
                  w is DropdownMenuItem<String> &&
                  '${w.key}'.contains('imp-field-1-option-'),
            ),
          )
          .map((w) => w.value)
          .toList();
      // The suggestion first, then the other fields; each once in the button.
      expect(items.take(3), ['product_type', 'code', 'name_nl']);
      expect(
        find.descendant(
          of: find.byKey(const ValueKey('imp-field-1-option-product_type')),
          matching: find.text('Suggested'),
        ),
        findsWidgets,
      );
      await tester.tapAt(const Offset(5, 5));
      await tester.pumpAndSettle();
      // The non-ISO language part offers no member, but every company language does.
      await tester.tap(find.byKey(const ValueKey('imp-field-2-null')));
      await tester.pumpAndSettle();
      expect(find.text('name_es').last, findsOneWidget);
      await tester.tap(find.text('name_es').last);
      await tester.pumpAndSettle();
      expect(state(tester).fields[2], 'name_es');
    });

    testWidgets('an unpaired column gets a new additional field', (
      tester,
    ) async {
      await toColumns(tester, server());
      expect(state(tester).fields[3], isNull);
      await tester.tap(find.byKey(const ValueKey('imp-new-field-3')));
      await tester.pumpAndSettle();
      // The inactive definition's key is taken; the values make it a choice.
      final key = tester.widget<TextField>(
        find.byKey(const ValueKey('imp-new-field-key')),
      );
      expect(key.controller!.text, 'legacy_colour_2');
      // The focus moves into the dialog.
      final editable = tester.widget<EditableText>(
        find.descendant(
          of: find.byKey(const ValueKey('imp-new-field-key')),
          matching: find.byType(EditableText),
        ),
      );
      expect(editable.focusNode.hasFocus, isTrue);
      expect(find.text('Legacy colour'), findsOneWidget);
      expect(find.text('Choice'), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey('imp-new-field-create')));
      await tester.pumpAndSettle();
      expect(created.single['key'], 'legacy_colour_2');
      expect(created.single['kind'], 'choice');
      expect(created.single['labels'], {'en': 'Legacy colour'});
      expect(state(tester).fields[3], 'cf_legacy_colour_2');
      expect(
        state(tester).custom.map((d) => d.key),
        contains('legacy_colour_2'),
      );
      expect(find.byKey(const ValueKey('imp-new-field-3')), findsNothing);
    });

    testWidgets('closing the dialog gives the focus back to the button', (
      tester,
    ) async {
      await toColumns(tester, server());
      await tester.tap(find.byKey(const ValueKey('imp-new-field-3')));
      await tester.pumpAndSettle();
      await tester.tap(find.text('Cancel'));
      await tester.pumpAndSettle();
      final focused = FocusManager.instance.primaryFocus!.context!;
      expect(
        find.descendant(
          of: find.byKey(const ValueKey('imp-new-field-3')),
          matching: find.byWidget(focused.widget),
        ),
        findsOneWidget,
      );
      expect(created, isEmpty);
      expect(state(tester).fields[3], isNull);
    });

    testWidgets('a refused key is said in the dialog', (tester) async {
      await toColumns(tester, server(failSecond: true));
      created.add({});
      await tester.tap(find.byKey(const ValueKey('imp-new-field-4')));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey('imp-new-field-create')));
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey('imp-new-field-error')), findsOneWidget);
      expect(state(tester).fields[4], isNull);
    });

    testWidgets('several columns at once, each one reported', (tester) async {
      await toColumns(tester, server(failSecond: true));
      await tester.tap(find.byKey(const ValueKey('imp-new-fields')));
      await tester.pumpAndSettle();
      // Rows for the unpaired columns, unchecked, labelled with the column.
      final rows = state(tester).fields.where((f) => f == null).length;
      expect(find.byType(CheckboxListTile), findsNWidgets(rows));
      expect(
        find.widgetWithText(CheckboxListTile, 'LEGACY_SINCE'),
        findsOneWidget,
      );
      final create = find.byKey(const ValueKey('imp-new-fields-create'));
      expect(tester.widget<FilledButton>(create).onPressed, isNull);
      for (final column in ['LEGACY_COLOUR', 'LEGACY_SINCE']) {
        final box = find.widgetWithText(CheckboxListTile, column);
        await tester.ensureVisible(box);
        await tester.pumpAndSettle();
        await tester.tap(box);
        await tester.pumpAndSettle();
      }
      expect(
        find.text(
          'The dates are written as DD/MM/YYYY: the column '
          'will be read with that pattern.',
        ),
        findsOneWidget,
      );
      await tester.tap(create);
      await tester.pumpAndSettle();
      expect(created.map((b) => b['key']), ['legacy_colour_2', 'legacy_since']);
      expect(find.text('Created'), findsOneWidget);
      expect(find.text('Failed: key taken'), findsOneWidget);
      expect(find.text('1 created, 1 failed.'), findsOneWidget);
      await tester.tap(find.byKey(const ValueKey('imp-new-fields-close')));
      await tester.pumpAndSettle();
      final s = state(tester);
      expect(s.fields[3], 'cf_legacy_colour_2');
      expect(s.fields[4], isNull);
    });

    testWidgets('a per-language field takes any ISO language', (tester) async {
      await toColumns(tester, server());
      final picker = find.byKey(const ValueKey('imp-lang-2-name_es'));
      expect(picker, findsNothing);
      final container = ProviderScope.containerOf(
        tester.element(find.byKey(const ValueKey('imp-row-2'))),
      );
      container.read(importWizardProvider.notifier).setField(2, 'name_es');
      await tester.pumpAndSettle();
      final dropdown = tester.widget<DropdownButtonFormField<String>>(picker);
      dropdown.onChanged!('sv');
      await tester.pumpAndSettle();
      expect(state(tester).fields[2], 'name_sv');
      expect(find.byKey(const ValueKey('imp-lang-2-name_sv')), findsOneWidget);
    });

    testWidgets('a field just created can be undone', (tester) async {
      await toColumns(tester, server());
      await tester.tap(find.byKey(const ValueKey('imp-new-fields')));
      await tester.pumpAndSettle();
      final box = find.widgetWithText(CheckboxListTile, 'LEGACY_COLOUR');
      await tester.ensureVisible(box);
      await tester.tap(box);
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey('imp-new-fields-create')));
      await tester.pumpAndSettle();
      expect(state(tester).fields[3], 'cf_legacy_colour_2');
      final undo = find.text('Undo (delete this field)');
      await tester.ensureVisible(undo);
      await tester.tap(undo);
      await tester.pumpAndSettle();
      expect(state(tester).fields[3], isNull);
      expect(
        state(tester).custom.map((d) => d.key),
        isNot(contains('legacy_colour_2')),
      );
      expect(undo, findsNothing);
      expect(tester.widget<CheckboxListTile>(box).onChanged, isNotNull);
    });

    testWidgets('the dialog stays open while the field is being created', (
      tester,
    ) async {
      final answer = Completer<void>();
      await toColumns(tester, server(hold: answer.future));
      await tester.tap(find.byKey(const ValueKey('imp-new-field-3')));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey('imp-new-field-create')));
      await tester.pump();
      // Neither the barrier nor Escape closes it.
      await tester.tapAt(const Offset(5, 5));
      await tester.pump();
      await tester.sendKeyEvent(LogicalKeyboardKey.escape);
      await tester.pump();
      expect(find.byType(NewFieldDialog), findsOneWidget);
      answer.complete();
      await tester.pumpAndSettle();
      expect(find.byType(NewFieldDialog), findsNothing);
      expect(state(tester).fields[3], 'cf_legacy_colour_2');
    });

    testWidgets('a field made by an attempt whose answer was lost is chosen', (
      tester,
    ) async {
      await toColumns(tester, server(lostAnswer: true));
      await tester.tap(find.byKey(const ValueKey('imp-new-field-3')));
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey('imp-new-field-create')));
      await tester.pumpAndSettle();
      expect(find.byType(NewFieldDialog), findsNothing);
      expect(state(tester).fields[3], 'cf_legacy_colour_2');
      expect(
        find.text(
          'Additional field legacy_colour_2 already existed and was chosen '
          'for LEGACY_COLOUR.',
        ),
        findsOneWidget,
      );
    });

    testWidgets('without the permission there is no action', (tester) async {
      await toColumns(tester, server(permissions: ['imports.admin']));
      expect(find.byKey(const ValueKey('imp-new-field-3')), findsNothing);
      expect(find.byKey(const ValueKey('imp-new-fields')), findsNothing);
    });
  });
}
