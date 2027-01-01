import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:tradocraft_app/app/api.dart';
import 'package:tradocraft_app/features/finance/finance_settings_page.dart';
import 'package:tradocraft_app/features/finance/payment_runs_page.dart';
import 'package:tradocraft_app/features/finance/supplier_bank_accounts_page.dart';
import 'package:tradocraft_app/l10n/app_localizations.dart';

import 'fake_http.dart';

const _write = ['finance.read', 'payments.write'];
const _approve = ['finance.read', 'payments.write', 'payments.approve'];

Map<String, Object?> _item({
  String kind = 'invoice',
  String amount = '121.00',
}) => {
  'line_id': 'l-$kind',
  'invoice_id': 'i-$kind',
  'invoice_number': kind == 'invoice' ? 'SI2027-00001' : 'SI2027-00002',
  'supplier_invoice_number': kind == 'invoice' ? 'A-1' : 'A-CN',
  'kind': kind,
  'due_date': '2027-03-03',
  'amount': amount,
};

Map<String, Object?> _payment({bool removed = false}) => {
  'id': 'p1',
  'seq': 1,
  'supplier_id': 's1',
  'supplier_name': 'Acme Motors',
  'iban': 'BE71096123456769',
  'bic': 'GKCCBEBB',
  'holder': '',
  'amount': '90.75',
  'remittance': 'Invoices A-1 less credit notes A-CN',
  'structured': '',
  'end_to_end_id': 'PR2027-00001-1',
  'removed': removed,
  'rejected': removed,
  'items': [_item(), _item(kind: 'credit_note', amount: '-30.25')],
};

Map<String, Object?> _run({String status = 'draft', bool removed = false}) => {
  'id': 'r1',
  'number': 'PR2027-00001',
  'bank_account_id': 'b1',
  'bank_iban': 'BE68539007547034',
  'journal_id': 'j1',
  'journal_code': 'BNK',
  'status': status,
  'due_by': '2027-03-10',
  'execution_date': '2027-03-05',
  'total': '90.75',
  'payment_count': 1,
  'created_by': 'u2',
  'created_at': '2027-03-01T00:00:00Z',
  'approved_by': null,
  'approved_at': null,
  'exported_at': null,
  'executed_at': null,
  'entry_id': null,
  'entry_number': null,
  'payments': [_payment(removed: removed)],
};

Map<String, Object?> _summary({String status = 'draft'}) =>
    Map.of(_run(status: status))..remove('payments');

Map<String, Object?> _account({bool confirmed = false}) => {
  'id': 'a1',
  'supplier_id': 's1',
  'supplier_name': 'Acme Motors',
  'iban': 'BE71096123456769',
  'bic': 'GKCCBEBB',
  'holder': '',
  'changed_by': 'u2',
  'changed_at': '2027-03-01T00:00:00Z',
  'confirmed_by': confirmed ? 'u3' : null,
  'confirmed_at': confirmed ? '2027-03-02T00:00:00Z' : null,
};

Future<void> _pump(WidgetTester tester, FakeHttp http, Widget page) async {
  tester.view.physicalSize = const Size(1200, 1600);
  tester.view.devicePixelRatio = 1;
  addTearDown(tester.view.reset);
  await tester.pumpWidget(
    ProviderScope(
      overrides: [dioProvider.overrideWithValue(fakeDio(http))],
      child: MaterialApp(
        locale: const Locale('en'),
        localizationsDelegates: AppLocalizations.localizationsDelegates,
        supportedLocales: AppLocalizations.supportedLocales,
        home: Scaffold(body: page),
      ),
    ),
  );
  await tester.pumpAndSettle();
}

Future<void> _tap(WidgetTester tester, String key) async {
  final f = find.byKey(ValueKey(key));
  await tester.ensureVisible(f);
  await tester.tap(f);
  await tester.pumpAndSettle();
}

/// The `onPressed` of the button with [key], null when it is disabled.
VoidCallback? _onPressed(WidgetTester tester, String key) =>
    tester.widget<ButtonStyleButton>(find.byKey(ValueKey(key))).onPressed;

void main() {
  group('payment runs', () {
    testWidgets('prepares a run and opens it, naming what was left out', (
      tester,
    ) async {
      final http = FakeHttp({
        'GET /api/v1/me': (_) => meJson(_write),
        'GET /api/v1/finance/payment-runs': (_) => [_summary()],
        'GET /api/v1/finance/payment-runs/bank-accounts': (_) => [
          {
            'id': 'b1',
            'iban': 'BE68539007547034',
            'journal_code': 'BNK',
            'journal_name': 'Bank',
          },
        ],
        'POST /api/v1/finance/payment-runs': (_) => {
          'run': _run(),
          'skipped': ['A-9: Other Supplier has no confirmed bank account'],
        },
        'GET /api/v1/finance/payment-runs/r1': (_) => _run(),
      });
      await _pump(tester, http, const PaymentRunsPage());
      expect(find.textContaining('PR2027-00001 · Draft'), findsOneWidget);
      expect(find.textContaining('1 transfer'), findsOneWidget);

      await _tap(tester, 'pay-new');
      expect(find.text('BNK · BE68539007547034'), findsOneWidget);
      await _tap(tester, 'pay-new-save');

      final sent = http.bodies['POST /api/v1/finance/payment-runs']! as Map;
      expect(sent['bank_account_id'], 'b1');
      expect(sent['due_by'], isNotNull);
      expect(sent['execution_date'], isNotNull);
      expect(
        find.textContaining('Other Supplier has no confirmed bank account'),
        findsOneWidget,
      );
      expect(find.byKey(const ValueKey('pay-run-title')), findsOneWidget);
      expect(find.textContaining('Acme Motors'), findsOneWidget);
    });

    testWidgets('without a bank account a run cannot be prepared', (
      tester,
    ) async {
      final http = FakeHttp({
        'GET /api/v1/me': (_) => meJson(_write),
        'GET /api/v1/finance/payment-runs': (_) => <Object>[],
        'GET /api/v1/finance/payment-runs/bank-accounts': (_) => <Object>[],
      });
      await _pump(tester, http, const PaymentRunsPage());
      expect(find.text('No payment runs yet.'), findsOneWidget);
      await _tap(tester, 'pay-new');
      expect(find.textContaining('Record a bank account'), findsOneWidget);
      expect(find.byKey(const ValueKey('pay-new-save')), findsNothing);
    });

    testWidgets('only an approver approves; the run shows what it pays', (
      tester,
    ) async {
      var status = 'draft';
      final http = FakeHttp({
        'GET /api/v1/me': (_) => meJson(_approve),
        'GET /api/v1/finance/payment-runs/r1': (_) => _run(status: status),
        'POST /api/v1/finance/payment-runs/r1/approve': (_) {
          status = 'approved';
          return _run(status: status);
        },
      });
      await _pump(tester, http, PaymentRunView(id: 'r1', onBack: () {}));
      expect(_onPressed(tester, 'pay-approve'), isNotNull);
      expect(find.byKey(const ValueKey('pay-export')), findsNothing);

      await _tap(tester, 'pay-payment-1');
      expect(find.textContaining('A-CN · credit note'), findsOneWidget);
      expect(
        find.textContaining('Invoices A-1 less credit notes'),
        findsOneWidget,
      );

      await _tap(tester, 'pay-approve');
      expect(
        http.requests,
        contains('POST /api/v1/finance/payment-runs/r1/approve'),
      );
      expect(find.byKey(const ValueKey('pay-approve')), findsNothing);
      expect(find.byKey(const ValueKey('pay-export')), findsOneWidget);
    });

    testWidgets('without payments.approve the approve button is off', (
      tester,
    ) async {
      final http = FakeHttp({
        'GET /api/v1/me': (_) => meJson(_write),
        'GET /api/v1/finance/payment-runs/r1': (_) => _run(),
      });
      await _pump(tester, http, PaymentRunView(id: 'r1', onBack: () {}));
      expect(_onPressed(tester, 'pay-approve'), isNull);
      // The preparer can still take a transfer out of the draft.
      expect(find.byKey(const ValueKey('pay-remove-1')), findsOneWidget);
    });

    testWidgets('an exported run is cancelled only once the file was not '
        'uploaded', (tester) async {
      final http = FakeHttp({
        'GET /api/v1/me': (_) => meJson(_write),
        'GET /api/v1/finance/payment-runs/r1': (_) => _run(status: 'exported'),
        'POST /api/v1/finance/payment-runs/r1/cancel': (_) =>
            _run(status: 'cancelled'),
      });
      await _pump(tester, http, PaymentRunView(id: 'r1', onBack: () {}));
      expect(find.byKey(const ValueKey('pay-download')), findsOneWidget);
      expect(find.byKey(const ValueKey('pay-execute')), findsOneWidget);

      await _tap(tester, 'pay-cancel');
      expect(_onPressed(tester, 'pay-cancel-confirm'), isNull);
      await _tap(tester, 'pay-cancel-not-uploaded');
      await _tap(tester, 'pay-cancel-confirm');
      expect(http.bodies['POST /api/v1/finance/payment-runs/r1/cancel'], {
        'not_uploaded': true,
      });
    });

    testWidgets('an exported run is booked as paid on a chosen day', (
      tester,
    ) async {
      final http = FakeHttp({
        'GET /api/v1/me': (_) => meJson(_write),
        'GET /api/v1/finance/payment-runs/r1': (_) => _run(status: 'exported'),
        'POST /api/v1/finance/payment-runs/r1/execute': (_) =>
            _run(status: 'executed'),
      });
      await _pump(tester, http, PaymentRunView(id: 'r1', onBack: () {}));
      await _tap(tester, 'pay-execute');
      await tester.tap(find.text('OK'));
      await tester.pumpAndSettle();
      final sent =
          http.bodies['POST /api/v1/finance/payment-runs/r1/execute']! as Map;
      expect(sent['date'], isNotNull);
    });

    testWidgets('a transfer leaves an exported run only once the bank rejected '
        'it, and the file goes with it', (tester) async {
      var removed = false;
      final http = FakeHttp({
        'GET /api/v1/me': (_) => meJson(_write),
        'GET /api/v1/finance/payment-runs/r1': (_) =>
            _run(status: 'exported', removed: removed),
        'POST /api/v1/finance/payment-runs/r1/payments/p1/remove': (_) {
          removed = true;
          return _run(status: 'exported', removed: true);
        },
      });
      await _pump(tester, http, PaymentRunView(id: 'r1', onBack: () {}));
      expect(find.byKey(const ValueKey('pay-download')), findsOneWidget);
      await _tap(tester, 'pay-remove-1');
      expect(_onPressed(tester, 'pay-reject-confirm'), isNull);
      await _tap(tester, 'pay-bank-rejected');
      await _tap(tester, 'pay-reject-confirm');
      expect(
        http.bodies['POST /api/v1/finance/payment-runs/r1/payments/p1/remove'],
        {'bank_rejected': true},
      );
      expect(find.byKey(const ValueKey('pay-download')), findsNothing);
    });

    testWidgets('the booking of an executed run is undone after a question', (
      tester,
    ) async {
      var status = 'executed';
      final http = FakeHttp({
        'GET /api/v1/me': (_) => meJson(_write),
        'GET /api/v1/finance/payment-runs/r1': (_) => _run(status: status),
        'POST /api/v1/finance/payment-runs/r1/undo-execution': (_) {
          status = 'exported';
          return _run(status: status);
        },
      });
      await _pump(tester, http, PaymentRunView(id: 'r1', onBack: () {}));
      await _tap(tester, 'pay-undo');
      await _tap(tester, 'pay-undo-confirm');
      expect(find.byKey(const ValueKey('pay-execute')), findsOneWidget);
      expect(find.byKey(const ValueKey('pay-undo')), findsNothing);
    });
  });

  group('supplier bank accounts', () {
    testWidgets('a second person confirms the IBAN they saw', (tester) async {
      final http = FakeHttp({
        'GET /api/v1/me': (_) => meJson(_approve),
        'GET /api/v1/finance/supplier-bank-accounts': (_) => [_account()],
        'POST /api/v1/finance/suppliers/s1/bank-account/confirm': (_) =>
            _account(confirmed: true),
      });
      await _pump(tester, http, const SupplierBankAccountsPage());
      expect(find.textContaining('BE71096123456769'), findsOneWidget);
      expect(find.byTooltip('Waiting for confirmation'), findsOneWidget);

      await _tap(tester, 'sba-confirm-s1');
      expect(find.textContaining('Confirm only once'), findsOneWidget);
      await _tap(tester, 'sba-confirm-ok');
      expect(
        http.bodies['POST /api/v1/finance/suppliers/s1/bank-account/confirm'],
        {'iban': 'BE71096123456769', 'bic': 'GKCCBEBB', 'holder': ''},
      );
    });

    testWidgets('without payments.approve there is no confirm button', (
      tester,
    ) async {
      final http = FakeHttp({
        'GET /api/v1/me': (_) => meJson(_write),
        'GET /api/v1/finance/supplier-bank-accounts': (_) => [_account()],
      });
      await _pump(tester, http, const SupplierBankAccountsPage());
      expect(find.byKey(const ValueKey('sba-confirm-s1')), findsNothing);
      expect(find.byKey(const ValueKey('sba-delete-s1')), findsOneWidget);
    });

    testWidgets('changing an account sends IBAN, BIC and holder', (
      tester,
    ) async {
      final http = FakeHttp({
        'GET /api/v1/me': (_) => meJson(_write),
        'GET /api/v1/finance/supplier-bank-accounts': (_) => [
          _account(confirmed: true),
        ],
        'PUT /api/v1/finance/suppliers/s1/bank-account': (_) => _account(),
      });
      await _pump(tester, http, const SupplierBankAccountsPage());
      await tester.tap(find.text('Acme Motors'));
      await tester.pumpAndSettle();
      await tester.enterText(
        find.byKey(const ValueKey('sba-iban')),
        'BE68 5390 0754 7034',
      );
      await tester.enterText(
        find.byKey(const ValueKey('sba-holder')),
        'Acme Motors Holding',
      );
      await _tap(tester, 'sba-save');
      expect(http.bodies['PUT /api/v1/finance/suppliers/s1/bank-account'], {
        'iban': 'BE68 5390 0754 7034',
        'bic': 'GKCCBEBB',
        'holder': 'Acme Motors Holding',
      });
    });

    testWidgets('the filter lists only the accounts waiting for confirmation', (
      tester,
    ) async {
      final http = FakeHttp({
        'GET /api/v1/me': (_) => meJson(_write),
        'GET /api/v1/finance/supplier-bank-accounts': (_) => <Object>[],
      });
      await _pump(tester, http, const SupplierBankAccountsPage());
      expect(find.text('No supplier bank accounts.'), findsOneWidget);
      await _tap(tester, 'sba-unconfirmed');
      expect(http.queries.last['unconfirmed'], true);
    });
  });

  group('finance settings', () {
    Map<String, Object?> settings({bool onePerson = false}) => {
      'quantity_tolerance_pct': '0.00',
      'price_tolerance_pct': '2.00',
      'payments_one_person': onePerson,
      'updated_at': '2027-03-01T00:00:00Z',
    };

    testWidgets('the one-person switch is sent only when it changed', (
      tester,
    ) async {
      final http = FakeHttp({
        'GET /api/v1/me': (_) => meJson(['finance.approve', ..._approve]),
        'GET /api/v1/finance/settings': (_) => settings(),
        'PUT /api/v1/finance/settings': (b) =>
            settings(onePerson: (b! as Map)['payments_one_person'] == true),
      });
      await _pump(tester, http, const FinanceSettingsPage());
      await _tap(tester, 'fin-settings-save');
      expect(
        (http.bodies['PUT /api/v1/finance/settings']! as Map).containsKey(
          'payments_one_person',
        ),
        isFalse,
      );

      await _tap(tester, 'fin-payments-one-person');
      await _tap(tester, 'fin-settings-save');
      expect(
        (http.bodies['PUT /api/v1/finance/settings']!
            as Map)['payments_one_person'],
        true,
      );
    });

    testWidgets('without payments.approve the switch is off', (tester) async {
      final http = FakeHttp({
        'GET /api/v1/me': (_) => meJson(['finance.approve']),
        'GET /api/v1/finance/settings': (_) => settings(),
      });
      await _pump(tester, http, const FinanceSettingsPage());
      final tile = tester.widget<SwitchListTile>(
        find.byKey(const ValueKey('fin-payments-one-person')),
      );
      expect(tile.onChanged, isNull);
    });
  });
}
