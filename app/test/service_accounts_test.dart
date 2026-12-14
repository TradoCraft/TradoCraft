import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/features/admin/service_accounts_page.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';

import 'fake_http.dart';

Map<String, Object?> _token(
  String id,
  String label, {
  String? revokedAt,
  String expiresAt = '2999-01-01T00:00:00Z',
  String? lastUsedAt,
}) => {
  'id': id,
  'label': label,
  'hint': '…ab12',
  'created_at': '2027-03-01T10:00:00Z',
  'expires_at': expiresAt,
  'revoked_at': ?revokedAt,
  'last_used_at': ?lastUsedAt,
};

Map<String, Object?> _account({List<Object?> tokens = const []}) => {
  'id': 'a1',
  'name': 'Pack deployer',
  'roles': ['admin'],
  'active': true,
  'created_at': '2027-03-01T10:00:00Z',
  'tokens': tokens,
};

Future<void> _pump(WidgetTester tester, FakeHttp http) async {
  tester.view.physicalSize = const Size(1400, 2000);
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
        home: const Scaffold(body: ServiceAccountsPage()),
      ),
    ),
  );
  await tester.pumpAndSettle();
}

void main() {
  test('a token signs in until it is revoked or expired', () {
    final now = DateTime.utc(2027, 3, 10);
    ApiTokenInfo t(Map<String, Object?> j) => ApiTokenInfo.fromJson(j);
    expect(tokenValid(t(_token('t', 'x')), now), isTrue);
    expect(
      tokenValid(t(_token('t', 'x', revokedAt: '2027-03-02T00:00:00Z')), now),
      isFalse,
    );
    expect(
      tokenValid(t(_token('t', 'x', expiresAt: '2027-03-09T00:00:00Z')), now),
      isFalse,
    );
  });

  testWidgets('an account is created with a name and roles', (tester) async {
    var accounts = <Object?>[];
    final http = FakeHttp({
      'GET /api/v1/admin/service-accounts': (_) => accounts,
      'GET /api/v1/roles': (_) => [
        {
          'role': 'admin',
          'permissions': ['a'],
        },
        {'role': 'viewer', 'permissions': <String>[]},
      ],
      'POST /api/v1/admin/service-accounts': (_) {
        accounts = [_account()];
        return _account();
      },
    });
    await _pump(tester, http);
    expect(find.text('No service accounts yet.'), findsOneWidget);

    await tester.tap(find.byKey(const ValueKey('sa-new')));
    await tester.pumpAndSettle();
    FilledButton save() =>
        tester.widget<FilledButton>(find.byKey(const ValueKey('sa-save')));
    expect(save().onPressed, isNull);
    await tester.enterText(
      find.byKey(const ValueKey('sa-name')),
      'Pack deployer',
    );
    await tester.tap(find.byKey(const ValueKey('sa-role-admin')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('sa-save')));
    await tester.pumpAndSettle();

    expect(http.bodies['POST /api/v1/admin/service-accounts'], {
      'name': 'Pack deployer',
      'roles': ['admin'],
      'active': true,
    });
    expect(find.text('Pack deployer'), findsOneWidget);
    expect(
      find.text('No tokens: this account cannot sign in yet.'),
      findsOneWidget,
    );
  });

  testWidgets('a new token is shown once and can be revoked', (tester) async {
    String? copied;
    tester.binding.defaultBinaryMessenger.setMockMethodCallHandler(
      SystemChannels.platform,
      (call) async {
        if (call.method == 'Clipboard.setData') {
          copied = (call.arguments as Map)['text'] as String?;
        }
        return null;
      },
    );
    var tokens = <Object?>[
      _token('old', 'Old machine', revokedAt: '2027-03-02T00:00:00Z'),
    ];
    final http = FakeHttp({
      'GET /api/v1/admin/service-accounts': (_) => [_account(tokens: tokens)],
      'POST /api/v1/admin/service-accounts/a1/tokens': (_) {
        tokens = [_token('t1', 'CI'), ...tokens];
        return {'token': 'tcs_secret', 'info': _token('t1', 'CI')};
      },
      'DELETE /api/v1/admin/service-accounts/a1/tokens/t1': (_) {
        tokens = [
          _token('t1', 'CI', revokedAt: '2027-03-11T00:00:00Z'),
          tokens.last,
        ];
        return null;
      },
    });
    await _pump(tester, http);
    expect(find.text('revoked 02/03/2027'), findsOneWidget);
    // A revoked token has no button to revoke it again.
    expect(find.byKey(const ValueKey('sa-revoke-old')), findsNothing);

    await tester.tap(find.byKey(const ValueKey('sa-token-a1')));
    await tester.pumpAndSettle();
    await tester.enterText(find.byKey(const ValueKey('sa-token-label')), 'CI');
    await tester.enterText(find.byKey(const ValueKey('sa-token-days')), '999');
    await tester.pumpAndSettle();
    FilledButton create() => tester.widget<FilledButton>(
      find.byKey(const ValueKey('sa-token-create')),
    );
    expect(create().onPressed, isNull);
    await tester.enterText(find.byKey(const ValueKey('sa-token-days')), '30');
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('sa-token-create')));
    await tester.pumpAndSettle();
    expect(http.bodies['POST /api/v1/admin/service-accounts/a1/tokens'], {
      'label': 'CI',
      'expires_in_days': 30,
    });
    expect(find.text('tcs_secret'), findsOneWidget);
    await tester.tap(find.byKey(const ValueKey('sa-token-copy')));
    await tester.pumpAndSettle();
    expect(copied, 'tcs_secret');
    await tester.tap(find.byKey(const ValueKey('sa-token-done')));
    await tester.pumpAndSettle();

    // The list has the token without its value.
    expect(find.text('tcs_secret'), findsNothing);
    expect(find.text('CI  …ab12'), findsOneWidget);
    expect(find.text('expires 01/01/2999 · never used'), findsOneWidget);

    await tester.tap(find.byKey(const ValueKey('sa-revoke-t1')));
    await tester.pumpAndSettle();
    await tester.tap(find.byKey(const ValueKey('sa-revoke-confirm')));
    await tester.pumpAndSettle();
    expect(
      http.requests,
      contains('DELETE /api/v1/admin/service-accounts/a1/tokens/t1'),
    );
    expect(find.text('revoked 11/03/2027'), findsOneWidget);
    expect(find.byKey(const ValueKey('sa-revoke-t1')), findsNothing);
  });
}
