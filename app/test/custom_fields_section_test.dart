import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';
import 'package:tradocraft_app/shared/custom_fields_logic.dart';
import 'package:tradocraft_app/shared/custom_fields_section.dart';

import 'fake_http.dart';

/// Additional fields (ADR 0118): the section of a record and the rules behind it.

Map<String, Object?> _def(
  String key,
  String kind, {
  bool active = true,
  Map<String, String>? labels,
  List<Map<String, Object?>> options = const [],
  int sort = 0,
}) => {
  'id': 'id-$key',
  'entity': 'customer',
  'key': key,
  'labels': labels ?? {'en': 'Label $key'},
  'kind': kind,
  'options': options,
  'sort_order': sort,
  'active': active,
};

Map<String, Object?> _values(Map<String, Object?> values, int version) => {
  'entity': 'customer',
  'record_id': 'c1',
  'values': values,
  'version': version,
};

const _valuesRoute = 'GET /api/v1/custom-fields/customer/c1';
const _putRoute = 'PUT /api/v1/custom-fields/customer/c1';

Future<void> _pump(
  WidgetTester tester,
  FakeHttp http, {
  String record = 'c1',
  Locale locale = const Locale('en'),
  ValueNotifier<bool>? dirty,
}) async {
  tester.view.physicalSize = const Size(1000, 2400);
  tester.view.devicePixelRatio = 1;
  addTearDown(tester.view.reset);
  await tester.pumpWidget(
    ProviderScope(
      overrides: [dioProvider.overrideWithValue(fakeDio(http))],
      child: MaterialApp(
        locale: locale,
        localizationsDelegates: [
          AppLocalizations.delegate,
          ...GlobalMaterialLocalizations.delegates,
        ],
        supportedLocales: AppLocalizations.supportedLocales,
        home: Scaffold(
          body: Consumer(
            builder: (context, ref, _) {
              ref.watch(meProvider);
              return SingleChildScrollView(
                child: CustomFieldsSection(
                  entity: CustomFieldEntity.customer,
                  recordId: record,
                  dirty: dirty,
                ),
              );
            },
          ),
        ),
      ),
    ),
  );
  await tester.pumpAndSettle();
}

FakeHttp _server({
  List<Map<String, Object?>>? defs,
  Map<String, Object?> values = const {},
  int version = 0,
  List<String> permissions = const ['customers.write'],
  Object? Function(Object?)? put,
}) => FakeHttp({
  'GET /api/v1/me': (_) => meJson(permissions),
  'GET /api/v1/custom-field-definitions': (_) => defs ?? [],
  _valuesRoute: (_) => _values(values, version),
  _putRoute: ?put,
});

Finder _saveButton() => find.byKey(const ValueKey('custom-fields-save'));

void main() {
  group('section', () {
    testWidgets('renders nothing, and reads no values, without definitions', (
      tester,
    ) async {
      final h = _server(defs: []);
      await _pump(tester, h);
      expect(
        find.byKey(const ValueKey('custom-fields-customer')),
        findsNothing,
      );
      expect(find.text('Additional fields'), findsNothing);
      expect(h.requests, isNot(contains(_valuesRoute)));
      expect(h.queries.last, {'entity': 'customer'});
    });

    testWidgets('renders nothing when only retired fields without a value', (
      tester,
    ) async {
      await _pump(tester, _server(defs: [_def('old', 'text', active: false)]));
      // The values are read to know whether a retired field holds one.
      await tester.pumpAndSettle();
      expect(
        find.byKey(const ValueKey('custom-fields-customer')),
        findsNothing,
      );
    });

    testWidgets(
      'one input per active definition, by kind, with the stored values',
      (tester) async {
        await _pump(
          tester,
          _server(
            defs: [
              _def('note', 'text'),
              _def('max_weight', 'number'),
              _def('price_on_request', 'boolean'),
              _def('valid_until', 'date'),
              _def(
                'service_region',
                'choice',
                options: [
                  {
                    'value': 'north',
                    'labels': {'en': 'North'},
                  },
                  {'value': 'south'},
                ],
              ),
            ],
            values: {
              'note': 'hi',
              'max_weight': '12.5',
              'price_on_request': true,
              'valid_until': '2026-12-01',
              'service_region': 'north',
            },
            version: 3,
          ),
        );
        expect(find.text('Additional fields'), findsOneWidget);
        expect(find.widgetWithText(TextField, 'hi'), findsOneWidget);
        expect(find.widgetWithText(TextField, '12.5'), findsOneWidget);
        expect(find.widgetWithText(TextField, '2026-12-01'), findsOneWidget);
        expect(find.text('Label price_on_request'), findsOneWidget);
        // The Yes/No and the choice show their stored value in a list.
        expect(find.text('Yes'), findsOneWidget);
        expect(find.text('North'), findsOneWidget);
        final number = tester.widget<TextField>(
          find.byKey(const ValueKey('cf-input-max_weight')),
        );
        expect(number.keyboardType.decimal, isTrue);
        // Nothing changed yet: nothing to save.
        expect(tester.widget<FilledButton>(_saveButton()).onPressed, isNull);
      },
    );

    testWidgets('labels follow the language of the screen', (tester) async {
      await _pump(
        tester,
        _server(
          defs: [
            _def('zone', 'text', labels: {'en': 'Zone', 'nl': 'Gebied'}),
          ],
        ),
        locale: const Locale('nl'),
      );
      expect(find.text('Gebied'), findsOneWidget);
    });

    testWidgets('saves only the changed keys with the version read', (
      tester,
    ) async {
      final h = _server(
        defs: [
          _def('a', 'text'),
          _def('b', 'number'),
          _def('c', 'boolean'),
          _def('d', 'text'),
        ],
        values: {'a': 'one', 'b': '5', 'c': true},
        version: 4,
        put: (_) => _values({'a': 'one', 'b': '7,5', 'd': 'new'}, 5),
      );
      await _pump(tester, h);
      await tester.enterText(find.byKey(const ValueKey('cf-input-b')), '7,5');
      await tester.pump();
      await tester.enterText(find.byKey(const ValueKey('cf-input-d')), ' new ');
      await tester.pump();
      // Yes/No back to not set.
      await tester.tap(find.byKey(const ValueKey('cf-input-c-1')));
      await tester.pumpAndSettle();
      await tester.tap(find.text('Not set').last);
      await tester.pumpAndSettle();
      await tester.tap(_saveButton());
      await tester.pumpAndSettle();
      expect(h.bodies[_putRoute], {
        'values': {'b': '7,5', 'c': null, 'd': 'new'},
        'expected_version': 4,
      });
      expect(find.text('Additional fields saved.'), findsOneWidget);
      // The saved state is the new baseline: nothing left to save.
      expect(tester.widget<FilledButton>(_saveButton()).onPressed, isNull);
    });

    testWidgets('a choice and a date are sent as their stored form', (
      tester,
    ) async {
      final h = _server(
        defs: [
          _def(
            'zone',
            'choice',
            options: [
              {
                'value': 'north',
                'labels': {'en': 'North'},
              },
            ],
          ),
          _def('valid_until', 'date'),
        ],
        put: (_) => _values({'zone': 'north', 'valid_until': '2026-05-04'}, 1),
      );
      await _pump(tester, h);
      await tester.tap(find.byKey(const ValueKey('cf-input-zone-1')));
      await tester.pumpAndSettle();
      await tester.tap(find.text('North').last);
      await tester.pumpAndSettle();
      await tester.tap(find.byKey(const ValueKey('cf-pick-valid_until')));
      await tester.pumpAndSettle();
      // Type the date in the picker's text entry mode.
      await tester.tap(find.byIcon(Icons.edit_outlined));
      await tester.pumpAndSettle();
      await tester.enterText(find.byType(TextField).last, '05/04/2026');
      await tester.pump();
      await tester.tap(find.text('OK'));
      await tester.pumpAndSettle();
      expect(find.widgetWithText(TextField, '2026-05-04'), findsOneWidget);
      await tester.tap(_saveButton());
      await tester.pumpAndSettle();
      expect(h.bodies[_putRoute], {
        'values': {'zone': 'north', 'valid_until': '2026-05-04'},
        'expected_version': 0,
      });
    });

    testWidgets('a date can be cleared', (tester) async {
      final h = _server(
        defs: [_def('valid_until', 'date')],
        values: {'valid_until': '2026-12-01'},
        version: 2,
        put: (_) => _values({}, 3),
      );
      await _pump(tester, h);
      await tester.tap(find.byKey(const ValueKey('cf-clear-valid_until')));
      await tester.pumpAndSettle();
      await tester.tap(_saveButton());
      await tester.pumpAndSettle();
      expect(h.bodies[_putRoute], {
        'values': {'valid_until': null},
        'expected_version': 2,
      });
    });

    testWidgets('a bad number is marked and nothing is sent', (tester) async {
      final h = _server(defs: [_def('max_weight', 'number')]);
      await _pump(tester, h);
      await tester.enterText(
        find.byKey(const ValueKey('cf-input-max_weight')),
        'abc',
      );
      await tester.pump();
      await tester.tap(_saveButton());
      await tester.pumpAndSettle();
      expect(find.text('Enter a number, for example 12.5.'), findsOneWidget);
      expect(
        find.text('Correct the marked fields and save again.'),
        findsOneWidget,
      );
      expect(h.requests, isNot(contains(_putRoute)));
      // Fixing it clears the mark.
      await tester.enterText(
        find.byKey(const ValueKey('cf-input-max_weight')),
        '12,5',
      );
      await tester.pump();
      await tester.pumpAndSettle();
      expect(find.text('Enter a number, for example 12.5.'), findsNothing);
    });

    testWidgets('a conflict reloads the values and says so', (tester) async {
      var served = 0;
      final h = FakeHttp({
        'GET /api/v1/me': (_) => meJson(['customers.write']),
        'GET /api/v1/custom-field-definitions': (_) => [_def('note', 'text')],
        _valuesRoute: (_) {
          served++;
          return served == 1
              ? _values({'note': 'mine'}, 1)
              : _values({'note': 'theirs'}, 2);
        },
        _putRoute: (_) => const FakeStatus(409, {
          'error': 'conflict',
          'code': 'record_changed',
          'message': 'changed',
        }),
      });
      await _pump(tester, h);
      await tester.enterText(
        find.byKey(const ValueKey('cf-input-note')),
        'edit',
      );
      await tester.pump();
      await tester.tap(_saveButton());
      await tester.pumpAndSettle();
      expect(find.textContaining('changed by someone else'), findsOneWidget);
      expect(find.widgetWithText(TextField, 'theirs'), findsOneWidget);
      expect(served, 2);
      // The person can redo the change against the new version.
      await tester.enterText(
        find.byKey(const ValueKey('cf-input-note')),
        'again',
      );
      await tester.pump();
      await tester.pumpAndSettle();
      expect(tester.widget<FilledButton>(_saveButton()).onPressed, isNotNull);
    });

    testWidgets('a failed recovery reload keeps the draft and can be retried', (
      tester,
    ) async {
      var gets = 0;
      var puts = 0;
      final h = FakeHttp({
        'GET /api/v1/me': (_) => meJson(['customers.write']),
        'GET /api/v1/custom-field-definitions': (_) => [_def('note', 'text')],
        _valuesRoute: (_) {
          gets++;
          if (gets == 2) {
            return const FakeStatus(500, {
              'error': 'internal',
              'message': 'boom',
            });
          }
          return gets == 1
              ? _values({'note': 'mine'}, 1)
              : _values({'note': 'theirs'}, 2);
        },
        _putRoute: (_) {
          puts++;
          return const FakeStatus(409, {
            'error': 'conflict',
            'code': 'record_changed',
            'message': 'changed',
          });
        },
      });
      await _pump(tester, h);
      await tester.enterText(
        find.byKey(const ValueKey('cf-input-note')),
        'edit',
      );
      await tester.pump();
      await tester.tap(_saveButton());
      await tester.pumpAndSettle();
      // The values of the other person were not read: no claim that they are shown.
      expect(find.textContaining('changed by someone else'), findsNothing);
      expect(find.textContaining('boom'), findsOneWidget);
      expect(find.widgetWithText(TextField, 'edit'), findsOneWidget);
      expect(tester.widget<FilledButton>(_saveButton()).onPressed, isNull);
      await tester.tap(find.byKey(const ValueKey('custom-fields-reload')));
      await tester.pumpAndSettle();
      // The reload is a GET only: no second PUT.
      expect(puts, 1);
      expect(find.widgetWithText(TextField, 'theirs'), findsOneWidget);
      expect(find.byKey(const ValueKey('custom-fields-reload')), findsNothing);
    });

    testWidgets('a reload that answers late does not replace a newer one', (
      tester,
    ) async {
      var gets = 0;
      final held = Completer<void>();
      final h = FakeHttp({
        'GET /api/v1/me': (_) => meJson(['customers.write']),
        'GET /api/v1/custom-field-definitions': (_) => [_def('note', 'text')],
        _valuesRoute: (_) async {
          final n = ++gets;
          if (n == 2) {
            return const FakeStatus(500, {
              'error': 'internal',
              'message': 'boom',
            });
          }
          if (n == 3) {
            await held.future;
            return _values({'note': 'stale'}, 2);
          }
          return n == 1
              ? _values({'note': 'mine'}, 1)
              : _values({'note': 'theirs'}, 3);
        },
        _putRoute: (_) => const FakeStatus(409, {
          'error': 'conflict',
          'code': 'record_changed',
          'message': 'changed',
        }),
      });
      await _pump(tester, h);
      await tester.enterText(
        find.byKey(const ValueKey('cf-input-note')),
        'edit',
      );
      await tester.pump();
      await tester.tap(_saveButton());
      await tester.pumpAndSettle();
      // Reload tapped twice: the first answer is held back, the second is adopted.
      await tester.tap(find.byKey(const ValueKey('custom-fields-reload')));
      await tester.pump();
      await tester.tap(find.byKey(const ValueKey('custom-fields-reload')));
      await tester.pumpAndSettle();
      expect(find.widgetWithText(TextField, 'theirs'), findsOneWidget);
      await tester.enterText(
        find.byKey(const ValueKey('cf-input-note')),
        'newer',
      );
      await tester.pump();
      held.complete();
      await tester.pumpAndSettle();
      expect(gets, 4);
      expect(find.widgetWithText(TextField, 'newer'), findsOneWidget);
      expect(find.widgetWithText(TextField, 'stale'), findsNothing);
    });

    testWidgets('tells the owner whether the draft is unsaved', (tester) async {
      final dirty = ValueNotifier(false);
      final h = _server(
        defs: [_def('note', 'text')],
        put: (_) => _values({'note': 'x'}, 1),
      );
      await _pump(tester, h, dirty: dirty);
      expect(dirty.value, isFalse);
      await tester.enterText(find.byKey(const ValueKey('cf-input-note')), 'x');
      await tester.pumpAndSettle();
      expect(dirty.value, isTrue);
      await tester.tap(_saveButton());
      await tester.pumpAndSettle();
      expect(dirty.value, isFalse);
    });

    testWidgets('a stored value shows even when the draft differs', (
      tester,
    ) async {
      var active = true;
      final h = FakeHttp({
        'GET /api/v1/me': (_) => meJson(['customers.write']),
        'GET /api/v1/custom-field-definitions': (_) => [
          _def('note', 'text', active: active),
        ],
        _valuesRoute: (_) => _values({'note': 'stored'}, 1),
      });
      await _pump(tester, h);
      await tester.enterText(
        find.byKey(const ValueKey('cf-input-note')),
        'draft',
      );
      await tester.pump();
      // The field is retired meanwhile: it is read-only and shows what is stored.
      active = false;
      ProviderScope.containerOf(
        tester.element(find.byType(CustomFieldsSection)),
      ).invalidate(customFieldDefinitionsProvider(CustomFieldEntity.customer));
      await tester.pumpAndSettle();
      expect(find.byKey(const ValueKey('cf-view-note')), findsOneWidget);
      expect(find.text('stored'), findsOneWidget);
      expect(find.text('draft'), findsNothing);
    });

    for (final stored in [
      '1899-12-31',
      '2200-01-02',
      '0001-01-01',
      '0000-06-15',
    ]) {
      testWidgets('the date picker opens on $stored', (tester) async {
        final h = _server(
          defs: [_def('valid_until', 'date')],
          values: {'valid_until': stored},
          version: 1,
        );
        await _pump(tester, h);
        await tester.tap(find.byKey(const ValueKey('cf-pick-valid_until')));
        await tester.pumpAndSettle();
        expect(tester.takeException(), isNull);
        expect(find.text('OK'), findsOneWidget);
        // The date the picker opened on comes back unchanged.
        await tester.tap(find.text('OK'));
        await tester.pumpAndSettle();
        expect(tester.takeException(), isNull);
        expect(find.widgetWithText(TextField, stored), findsOneWidget);
      });
    }

    testWidgets('another server refusal is shown as it is', (tester) async {
      final h = _server(
        defs: [_def('note', 'text')],
        put: (_) => const FakeStatus(422, {
          'error': 'validation',
          'message': 'note is too long',
        }),
      );
      await _pump(tester, h);
      await tester.enterText(find.byKey(const ValueKey('cf-input-note')), 'x');
      await tester.pump();
      await tester.tap(_saveButton());
      await tester.pumpAndSettle();
      expect(find.text('note is too long'), findsOneWidget);
    });

    testWidgets('without the write permission the values are read-only', (
      tester,
    ) async {
      await _pump(
        tester,
        _server(
          permissions: ['customers.read'],
          defs: [
            _def('note', 'text'),
            _def('price_on_request', 'boolean'),
            _def(
              'zone',
              'choice',
              options: [
                {
                  'value': 'north',
                  'labels': {'en': 'North'},
                },
              ],
            ),
            _def('empty', 'text'),
          ],
          values: {'note': 'hi', 'price_on_request': false, 'zone': 'north'},
        ),
      );
      expect(find.byType(TextField), findsNothing);
      expect(find.byType(DropdownButtonFormField<String>), findsNothing);
      expect(_saveButton(), findsNothing);
      expect(find.text('hi'), findsOneWidget);
      expect(find.text('No'), findsOneWidget);
      expect(find.text('North'), findsOneWidget);
      // A field without a value shows a dash.
      expect(find.text('—'), findsOneWidget);
    });

    testWidgets(
      'a retired field with a value is shown read-only, marked inactive',
      (tester) async {
        final h = _server(
          defs: [
            _def('note', 'text'),
            _def('old', 'text', active: false),
            _def('gone', 'text', active: false),
          ],
          values: {'old': 'kept'},
          put: (_) => _values({'old': 'kept', 'note': 'x'}, 1),
        );
        await _pump(tester, h);
        expect(find.text('Label old (inactive)'), findsOneWidget);
        expect(find.text('kept'), findsOneWidget);
        expect(find.byKey(const ValueKey('cf-input-old')), findsNothing);
        expect(find.text('Label gone (inactive)'), findsNothing);
        await tester.enterText(
          find.byKey(const ValueKey('cf-input-note')),
          'x',
        );
        await tester.pump();
        await tester.tap(_saveButton());
        await tester.pumpAndSettle();
        // The retired key is never sent.
        expect(h.bodies[_putRoute], {
          'values': {'note': 'x'},
          'expected_version': 0,
        });
      },
    );

    testWidgets('a stored choice that is no longer an option stays visible', (
      tester,
    ) async {
      await _pump(
        tester,
        _server(
          defs: [
            _def(
              'zone',
              'choice',
              options: [
                {'value': 'north'},
              ],
            ),
          ],
          values: {'zone': 'legacy'},
        ),
      );
      expect(find.text('legacy'), findsOneWidget);
    });

    testWidgets('a failed read of the values offers a retry', (tester) async {
      var fail = true;
      final h = FakeHttp({
        'GET /api/v1/me': (_) => meJson(['customers.write']),
        'GET /api/v1/custom-field-definitions': (_) => [_def('note', 'text')],
        _valuesRoute: (_) => fail
            ? const FakeStatus(500, {'error': 'internal', 'message': 'boom'})
            : _values({'note': 'ok'}, 1),
      });
      await _pump(tester, h);
      expect(find.textContaining('boom'), findsOneWidget);
      fail = false;
      await tester.tap(find.byKey(const ValueKey('custom-fields-retry')));
      await tester.pumpAndSettle();
      expect(find.widgetWithText(TextField, 'ok'), findsOneWidget);
      expect(find.textContaining('boom'), findsNothing);
    });
  });

  group('rules', () {
    CustomFieldDefinition def(
      String key,
      CustomFieldKind kind, {
      bool active = true,
    }) => CustomFieldDefinition(
      active: active,
      entity: CustomFieldEntity.customer,
      id: key,
      key: key,
      kind: kind,
      labels: {'en': key.toUpperCase()},
      options: const [],
      sortOrder: 0,
    );

    test('labels fall back to English, then any, then the key', () {
      final labels = {'fr': 'Zone', 'nl': '  '};
      expect(pickLabel(labels, 'fr', 'k'), 'Zone');
      expect(pickLabel(labels, 'nl', 'k'), 'Zone');
      expect(pickLabel({'en': 'Region'}, 'de', 'k'), 'Region');
      expect(pickLabel({}, 'en', 'k'), 'k');
      expect(pickLabel(null, 'en', 'k'), 'k');
    });

    test('decimals follow the server reading', () {
      for (final ok in [
        '12',
        '12.5',
        '12,5',
        '-3',
        '+0.5',
        '.5',
        '7.',
        ' 4 ',
      ]) {
        expect(isDecimal(ok), isTrue, reason: ok);
      }
      for (final bad in [
        '',
        '.',
        '-',
        '1.2.3',
        '1,2,3',
        'abc',
        '1e5',
        '12 5',
      ]) {
        expect(isDecimal(bad), isFalse, reason: bad);
      }
    });

    test('the length counts characters, not UTF-16 units', () {
      // Each emoji is two UTF-16 units but one character.
      final atLimit = '😀' * maxTextLength;
      expect(atLimit.length, maxTextLength * 2);
      expect(draftProblem(CustomFieldKind.text, atLimit), isNull);
      expect(
        draftProblem(CustomFieldKind.text, '$atLimit😀'),
        DraftProblem.tooLong,
      );
      expect(
        draftProblem(CustomFieldKind.text, '${'a' * maxTextLength}b'),
        DraftProblem.tooLong,
      );
    });

    test('the picker range covers the dates the server accepts', () {
      expect(pickerFirstDate.isAfter(DateTime(0)), isFalse);
      expect(pickerFirstDate.isAfter(DateTime(1899, 12, 31)), isFalse);
      expect(clampPickerDate(DateTime(0, 6, 15)), DateTime(0, 6, 15));
      expect(pickerLastDate.isBefore(DateTime(2200, 1, 2)), isFalse);
      expect(clampPickerDate(DateTime(2026, 5, 4)), DateTime(2026, 5, 4));
      expect(clampPickerDate(DateTime(-5)), pickerFirstDate);
      expect(clampPickerDate(DateTime(10000)), pickerLastDate);
    });

    test('drafts become typed JSON', () {
      expect(valueOfDraft(CustomFieldKind.text, '  '), isNull);
      expect(valueOfDraft(CustomFieldKind.text, ' a '), 'a');
      expect(valueOfDraft(CustomFieldKind.boolean, 'true'), true);
      expect(valueOfDraft(CustomFieldKind.boolean, 'false'), false);
      expect(valueOfDraft(CustomFieldKind.number, '12,5'), '12,5');
      expect(draftProblem(CustomFieldKind.number, 'x'), DraftProblem.number);
      expect(
        draftProblem(CustomFieldKind.date, '2026-02-30'),
        DraftProblem.date,
      );
      expect(draftProblem(CustomFieldKind.date, '2026-02-28'), isNull);
      expect(
        draftProblem(CustomFieldKind.text, 'x' * 2001),
        DraftProblem.tooLong,
      );
      expect(draftProblem(CustomFieldKind.text, 'x' * 2000), isNull);
    });

    test('stored values become drafts', () {
      expect(draftsOf({'a': 'x', 'b': true, 'c': null}), {
        'a': 'x',
        'b': 'true',
        'c': '',
      });
      expect(draftsOf(null), isEmpty);
    });

    test('only changed active keys are sent', () {
      final defs = [
        def('a', CustomFieldKind.text),
        def('b', CustomFieldKind.boolean),
        def('c', CustomFieldKind.text),
        def('old', CustomFieldKind.text, active: false),
      ];
      final base = draftsOf({'a': 'x', 'b': true, 'old': 'keep'});
      final now = {...base, 'a': 'x ', 'b': '', 'old': 'edited'};
      expect(changedValues(defs, base, now).changes, {'b': null});
      now['c'] = 'new';
      expect(changedValues(defs, base, now).changes, {'b': null, 'c': 'new'});
      final bad = changedValues(
        [def('n', CustomFieldKind.number)],
        {},
        {'n': 'abc'},
      );
      expect(bad.problems, {'n': DraftProblem.number});
      expect(bad.changes, isEmpty);
    });

    test('nothing shows without active fields or stored values', () {
      final defs = [def('old', CustomFieldKind.text, active: false)];
      expect(showsAnything(defs, {}), isFalse);
      expect(showsAnything(defs, {'old': 'v'}), isTrue);
      expect(showsAnything([def('a', CustomFieldKind.text)], {}), isTrue);
      expect(showsAnything([], {}), isFalse);
    });

    test('entities map to their write permission', () {
      expect(writePermission(CustomFieldEntity.contact), 'contacts.write');
      expect(writePermission(CustomFieldEntity.supplier), 'purchasing.write');
      expect(writePermission(CustomFieldEntity.customer), 'customers.write');
      expect(writePermission(CustomFieldEntity.product), 'products.write');
    });
  });
}
