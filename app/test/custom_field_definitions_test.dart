import 'dart:async';

import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/features/admin/admin_page.dart';
import 'package:tradocraft_app/features/admin/custom_field_definitions_page.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';

import 'fake_http.dart';

/// Additional fields (ADR 0118): the administration of the definitions.

Map<String, Object?> _def(
  String key,
  String kind, {
  bool active = true,
  String entity = 'customer',
  Map<String, String>? labels,
  List<Map<String, Object?>> options = const [],
}) => {
  'id': 'id-$key',
  'entity': entity,
  'key': key,
  'labels': labels ?? {'en': 'Label $key'},
  'kind': kind,
  'options': options,
  'sort_order': 0,
  'active': active,
};

Future<void> _pump(
  WidgetTester tester,
  FakeHttp http, [
  Widget page = const CustomFieldDefinitionsPage(),
]) async {
  tester.view.physicalSize = const Size(1400, 2400);
  tester.view.devicePixelRatio = 1;
  addTearDown(tester.view.reset);
  await tester.pumpWidget(
    ProviderScope(
      overrides: [dioProvider.overrideWithValue(fakeDio(http))],
      child: MaterialApp(
        locale: const Locale('en'),
        localizationsDelegates: [
          AppLocalizations.delegate,
          ...GlobalMaterialLocalizations.delegates,
        ],
        supportedLocales: AppLocalizations.supportedLocales,
        home: Scaffold(
          body: Consumer(
            builder: (context, ref, _) {
              ref.watch(meProvider);
              return page;
            },
          ),
        ),
      ),
    ),
  );
  await tester.pumpAndSettle();
}

const _admin = ['custom_fields.admin'];

void main() {
  testWidgets('lists the definitions of the chosen entity, marking inactive', (
    tester,
  ) async {
    final h = FakeHttp({
      'GET /api/v1/me': (_) => meJson(_admin),
      'GET /api/v1/custom-field-definitions': (_) => [
        _def('service_region', 'choice'),
        _def('max_weight', 'number', active: false),
      ],
    });
    await _pump(tester, h);
    expect(find.text('Label service_region'), findsOneWidget);
    expect(find.textContaining('service_region · Choice'), findsOneWidget);
    expect(
      find.textContaining('max_weight · Number · inactive'),
      findsOneWidget,
    );
    expect(h.queries.last, {'entity': 'customer'});

    await tester.tap(find.text('Products'));
    await tester.pumpAndSettle();
    expect(h.queries.last, {'entity': 'product'});
  });

  testWidgets('shows an empty state', (tester) async {
    await _pump(
      tester,
      FakeHttp({
        'GET /api/v1/me': (_) => meJson(_admin),
        'GET /api/v1/custom-field-definitions': (_) => [],
      }),
    );
    expect(find.byKey(const ValueKey('cfdef-empty')), findsOneWidget);
  });

  testWidgets('creates a text field with a label per language', (tester) async {
    final h = FakeHttp({
      'GET /api/v1/me': (_) => meJson(_admin),
      'GET /api/v1/custom-field-definitions': (_) => [],
      'POST /api/v1/custom-field-definitions': (_) =>
          _def('service_region', 'text'),
    });
    await _pump(tester, h);
    await tester.tap(find.byKey(const ValueKey('cfdef-new')));
    await tester.pumpAndSettle();
    await tester.enterText(
      find.byKey(const ValueKey('cfdef-key')),
      'service_region',
    );
    await tester.enterText(
      find.byKey(const ValueKey('cfdef-label-en')),
      'Service region',
    );
    await tester.enterText(
      find.byKey(const ValueKey('cfdef-label-nl')),
      'Servicegebied',
    );
    await tester.tap(find.byKey(const ValueKey('cfdef-save')));
    await tester.pumpAndSettle();
    expect(h.bodies['POST /api/v1/custom-field-definitions'], {
      'entity': 'customer',
      'key': 'service_region',
      'kind': 'text',
      'labels': {'en': 'Service region', 'nl': 'Servicegebied'},
      'sort_order': 0,
      'active': true,
    });
    // The list is read again after the save.
    expect(
      h.requests.where((r) => r == 'GET /api/v1/custom-field-definitions'),
      hasLength(2),
    );
  });

  testWidgets('creates a choice with options labelled per language', (
    tester,
  ) async {
    final h = FakeHttp({
      'GET /api/v1/me': (_) => meJson(_admin),
      'GET /api/v1/custom-field-definitions': (_) => [],
      'POST /api/v1/custom-field-definitions': (_) => _def('zone', 'choice'),
    });
    await _pump(tester, h);
    await tester.tap(find.byKey(const ValueKey('cfdef-new')));
    await tester.pumpAndSettle();
    await tester.enterText(find.byKey(const ValueKey('cfdef-key')), 'zone');
    await tester.enterText(
      find.byKey(const ValueKey('cfdef-label-en')),
      'Zone',
    );
    await tester.tap(find.byKey(const ValueKey('cfdef-kind')));
    await tester.pumpAndSettle();
    await tester.tap(find.text('Choice').last);
    await tester.pumpAndSettle();
    // A choice needs options.
    await tester.tap(find.byKey(const ValueKey('cfdef-save')));
    await tester.pumpAndSettle();
    expect(
      find.text('A choice needs between 1 and 200 options.'),
      findsOneWidget,
    );
    expect(
      h.requests,
      isNot(contains('POST /api/v1/custom-field-definitions')),
    );

    await tester.tap(find.byKey(const ValueKey('cfdef-option-add')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('cfdef-save')));
    await tester.pumpAndSettle();
    expect(find.text('Every option needs a value.'), findsOneWidget);

    await tester.enterText(
      find.byKey(const ValueKey('cfdef-option-value-0')),
      'north',
    );
    await tester.enterText(
      find.byKey(const ValueKey('cfdef-option-label-0-en')),
      'North',
    );
    await tester.tap(find.byKey(const ValueKey('cfdef-option-add')));
    await tester.pumpAndSettle();
    await tester.enterText(
      find.byKey(const ValueKey('cfdef-option-value-1')),
      'north',
    );
    await tester.tap(find.byKey(const ValueKey('cfdef-save')));
    await tester.pumpAndSettle();
    expect(find.text('Option values must be unique.'), findsOneWidget);

    await tester.enterText(
      find.byKey(const ValueKey('cfdef-option-value-1')),
      'south',
    );
    await tester.tap(find.byKey(const ValueKey('cfdef-save')));
    await tester.pumpAndSettle();
    final body = h.bodies['POST /api/v1/custom-field-definitions'] as Map;
    expect(body['kind'], 'choice');
    expect(body['options'], [
      {
        'value': 'north',
        'labels': {'en': 'North'},
      },
      {'value': 'south', 'labels': <String, String>{}},
    ]);
  });

  testWidgets('refuses an invalid key, a missing label and a bad sort order', (
    tester,
  ) async {
    final h = FakeHttp({
      'GET /api/v1/me': (_) => meJson(_admin),
      'GET /api/v1/custom-field-definitions': (_) => [],
    });
    await _pump(tester, h);
    await tester.tap(find.byKey(const ValueKey('cfdef-new')));
    await tester.pumpAndSettle();
    await tester.enterText(find.byKey(const ValueKey('cfdef-key')), 'Bad Key');
    await tester.tap(find.byKey(const ValueKey('cfdef-save')));
    await tester.pumpAndSettle();
    expect(find.textContaining('lowercase letters'), findsOneWidget);

    await tester.enterText(find.byKey(const ValueKey('cfdef-key')), 'good_1');
    await tester.tap(find.byKey(const ValueKey('cfdef-save')));
    await tester.pumpAndSettle();
    expect(
      find.textContaining('label in at least one language'),
      findsOneWidget,
    );

    await tester.enterText(
      find.byKey(const ValueKey('cfdef-label-en')),
      'Good',
    );
    await tester.enterText(find.byKey(const ValueKey('cfdef-sort')), 'x');
    await tester.tap(find.byKey(const ValueKey('cfdef-save')));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('cfdef-error')), findsOneWidget);
    expect(
      h.requests,
      isNot(contains('POST /api/v1/custom-field-definitions')),
    );
  });

  testWidgets('editing fixes the key and the type', (tester) async {
    final h = FakeHttp({
      'GET /api/v1/me': (_) => meJson(_admin),
      'GET /api/v1/custom-field-definitions': (_) => [
        _def('max_weight', 'number'),
      ],
      'PUT /api/v1/custom-field-definitions/id-max_weight': (_) =>
          _def('max_weight', 'number'),
    });
    await _pump(tester, h);
    await tester.tap(find.byKey(const ValueKey('cfdef-edit-max_weight')));
    await tester.pumpAndSettle();
    final key = tester.widget<TextField>(
      find.byKey(const ValueKey('cfdef-key')),
    );
    expect(key.enabled, isFalse);
    final kind = tester.widget<DropdownButtonFormField<CustomFieldKind>>(
      find.byKey(const ValueKey('cfdef-kind')),
    );
    expect(kind.onChanged, isNull);
    await tester.enterText(
      find.byKey(const ValueKey('cfdef-label-en')),
      'Maximum weight',
    );
    await tester.tap(find.byKey(const ValueKey('cfdef-active')));
    await tester.tap(find.byKey(const ValueKey('cfdef-save')));
    await tester.pumpAndSettle();
    final body =
        h.bodies['PUT /api/v1/custom-field-definitions/id-max_weight'] as Map;
    expect(body['labels'], {'en': 'Maximum weight'});
    expect(body['active'], false);
    expect(body['kind'], 'number');
    expect(body['entity'], 'customer');
  });

  testWidgets('a server refusal of a change is shown and the dialog stays', (
    tester,
  ) async {
    const msg = 'the type of "max_weight" cannot change: records hold a value';
    final h = FakeHttp({
      'GET /api/v1/me': (_) => meJson(_admin),
      'GET /api/v1/custom-field-definitions': (_) => [
        _def('max_weight', 'number'),
      ],
      'PUT /api/v1/custom-field-definitions/id-max_weight': (_) =>
          const FakeStatus(409, {'error': 'conflict', 'message': msg}),
    });
    await _pump(tester, h);
    await tester.tap(find.byKey(const ValueKey('cfdef-edit-max_weight')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('cfdef-save')));
    await tester.pumpAndSettle();
    expect(find.text(msg), findsOneWidget);
    expect(find.byKey(const ValueKey('cfdef-save')), findsOneWidget);
  });

  testWidgets('the draft is locked while saving and kept when the save fails', (
    tester,
  ) async {
    final gate = Completer<void>();
    final h = FakeHttp({
      'GET /api/v1/me': (_) => meJson(_admin),
      'GET /api/v1/custom-field-definitions': (_) => [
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
      ],
      'PUT /api/v1/custom-field-definitions/id-zone': (_) async {
        await gate.future;
        return const FakeStatus(500, {
          'error': 'internal',
          'message': 'try later',
        });
      },
    });
    await _pump(tester, h);
    await tester.tap(find.byKey(const ValueKey('cfdef-edit-zone')));
    await tester.pumpAndSettle();
    await tester.enterText(
      find.byKey(const ValueKey('cfdef-label-en')),
      'Zone edited',
    );
    await tester.tap(find.byKey(const ValueKey('cfdef-save')));
    await tester.pump();
    bool enabled(String key) =>
        tester.widget<TextField>(find.byKey(ValueKey(key))).enabled ?? true;
    expect(enabled('cfdef-label-en'), isFalse);
    expect(enabled('cfdef-sort'), isFalse);
    expect(enabled('cfdef-option-value-0'), isFalse);
    expect(
      tester
          .widget<SwitchListTile>(find.byKey(const ValueKey('cfdef-active')))
          .onChanged,
      isNull,
    );
    expect(
      tester
          .widget<IconButton>(
            find.byKey(const ValueKey('cfdef-option-remove-0')),
          )
          .onPressed,
      isNull,
    );
    expect(
      tester
          .widget<TextButton>(find.byKey(const ValueKey('cfdef-option-add')))
          .onPressed,
      isNull,
    );
    gate.complete();
    await tester.pumpAndSettle();
    // The refusal is shown, the draft is intact and editable again.
    expect(find.text('try later'), findsOneWidget);
    expect(find.widgetWithText(TextField, 'Zone edited'), findsOneWidget);
    expect(find.byKey(const ValueKey('cfdef-option-value-0')), findsOneWidget);
    expect(enabled('cfdef-label-en'), isTrue);
  });

  testWidgets(
    'a failed refresh after a create shows the error, not an empty list',
    (tester) async {
      var reads = 0;
      final h = FakeHttp({
        'GET /api/v1/me': (_) => meJson(_admin),
        'GET /api/v1/custom-field-definitions': (_) {
          reads++;
          return reads == 1
              ? [_def('old', 'text')]
              : const FakeStatus(500, {'error': 'internal', 'message': 'boom'});
        },
        'POST /api/v1/custom-field-definitions': (_) => _def('fresh', 'text'),
      });
      await _pump(tester, h);
      await tester.tap(find.byKey(const ValueKey('cfdef-new')));
      await tester.pumpAndSettle();
      await tester.enterText(find.byKey(const ValueKey('cfdef-key')), 'fresh');
      await tester.enterText(
        find.byKey(const ValueKey('cfdef-label-en')),
        'Fresh',
      );
      await tester.tap(find.byKey(const ValueKey('cfdef-save')));
      await tester.pumpAndSettle();
      expect(find.textContaining('boom'), findsOneWidget);
      expect(find.byKey(const ValueKey('cfdef-retry')), findsOneWidget);
      expect(find.byKey(const ValueKey('cfdef-empty')), findsNothing);
    },
  );

  testWidgets('delete asks for confirmation and surfaces the 409 message', (
    tester,
  ) async {
    const msg =
        'additional field max_weight is in use and cannot be deleted; deactivate it instead';
    final h = FakeHttp({
      'GET /api/v1/me': (_) => meJson(_admin),
      'GET /api/v1/custom-field-definitions': (_) => [
        _def('max_weight', 'number'),
      ],
      'DELETE /api/v1/custom-field-definitions/id-max_weight': (_) =>
          const FakeStatus(409, {'error': 'conflict', 'message': msg}),
    });
    await _pump(tester, h);
    await tester.tap(find.byKey(const ValueKey('cfdef-del-max_weight')));
    await tester.pumpAndSettle();
    // The confirmation already points at deactivating.
    expect(find.textContaining('deactivate it instead'), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('cfdef-delete-confirm')));
    await tester.pumpAndSettle();
    expect(
      h.requests,
      contains('DELETE /api/v1/custom-field-definitions/id-max_weight'),
    );
    expect(find.text(msg), findsOneWidget);
    expect(find.text('Label max_weight'), findsOneWidget);
  });

  testWidgets('a deleted field leaves the list', (tester) async {
    var gone = false;
    final h = FakeHttp({
      'GET /api/v1/me': (_) => meJson(_admin),
      'GET /api/v1/custom-field-definitions': (_) =>
          gone ? [] : [_def('unused', 'text')],
      'DELETE /api/v1/custom-field-definitions/id-unused': (_) {
        gone = true;
        return null;
      },
    });
    await _pump(tester, h);
    await tester.tap(find.byKey(const ValueKey('cfdef-del-unused')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('cfdef-delete-confirm')));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('cfdef-empty')), findsOneWidget);
  });

  testWidgets('the tab is in the administration only with the permission', (
    tester,
  ) async {
    await _pump(
      tester,
      FakeHttp({
        'GET /api/v1/me': (_) => meJson([..._admin, 'products.write']),
        'GET /api/v1/custom-field-definitions': (_) => [],
        'GET /api/v1/attribute-definitions': (_) => [],
      }),
      const AdminPage(),
    );
    expect(find.text('Additional fields'), findsOneWidget);
    await tester.tap(find.text('Additional fields'));
    await tester.pumpAndSettle();
    expect(find.byKey(const ValueKey('cfdef-new')), findsOneWidget);

    await _pump(
      tester,
      FakeHttp({
        'GET /api/v1/me': (_) => meJson(['products.write']),
        'GET /api/v1/attribute-definitions': (_) => [],
      }),
      const AdminPage(),
    );
    expect(find.text('Additional fields'), findsNothing);
  });
}
