import 'package:decimal/decimal.dart';
import 'package:dio/dio.dart';

import '../../shared/format.dart' show businessToday;
import 'model.dart';
import 'simulated_orders.dart';
import 'simulated_statement.dart';

/// An unpaid invoice from the program the company used before TradoCraft.
typedef TutorialOldInvoice = ({
  String number,
  String customer,
  int daysLate,
  String amount,
});

/// The late invoice that chapter 45 is about, of the demo customer Bêta Industrie.
const TutorialOldInvoice tutorialLateInvoice = (
  number: 'F-0118',
  customer: 'C0002',
  daysLate: 45,
  amount: '1240.00',
);

/// Every old invoice of chapter 45.
const tutorialOldInvoices = <TutorialOldInvoice>[
  tutorialLateInvoice,
  (number: 'F-0131', customer: 'C0001', daysLate: 5, amount: '310.00'),
];

/// What Bêta pays of its invoice.
final tutorialPartPayment = Decimal.fromInt(500);

/// The file of the bank statement with that payment.
final tutorialPartPaymentFile = tutorialStatementFile(
  tutorialLateInvoice.number,
);

const _memo = {
  'en': 'Open invoice from our old program',
  'nl': 'Openstaande factuur uit ons oude programma',
  'fr': 'Facture ouverte de notre ancien programme',
  'de': 'Offene Rechnung aus unserem alten Programm',
  'es': 'Factura pendiente de nuestro programa anterior',
};

/// The entry of old invoice [number] in a list of entries, unless it was reversed. The reversal
/// carries the number too.
Map? tutorialOldEntry(Object? entries, String number) {
  final all = tutorialRecords(entries)
      .where((e) => e['reference'] == number)
      .toList();
  final reversed = {for (final e in all) ?e['reversed_of']};
  return all
      .where((e) => e['reversed_of'] == null && !reversed.contains(e['id']))
      .firstOrNull;
}

/// The customer who owes what is in [entry].
String? tutorialEntryCustomer(Object? entry) {
  final lines = entry is Map ? entry['lines'] : null;
  if (lines is! List) return null;
  final id = lines
      .whereType<Map>()
      .map((l) => l['partner_id'])
      .nonNulls
      .firstOrNull;
  return id == null ? null : '$id';
}

/// Puts the old invoices in the books as opening balances, as a company does when it starts with
/// TradoCraft, and captures the customer of the late one. What an earlier attempt left is used.
Future<Map<String, String>> enterTutorialOldInvoices(ActionHost host) async {
  Future<Object?> read(String path, [Map<String, Object?>? query]) async =>
      (await host.dio.get<Object?>(
        '/api/v1$path',
        queryParameters: query,
      )).data;
  Future<Map> post(String path, Object data) async =>
      (await host.dio.post<Object?>('/api/v1$path', data: data)).data as Map;

  Future<Object> account(String role) async {
    final found = tutorialRecords(await read('/accounting/account-mappings'))
        .where(
          (m) =>
              m['role'] == role &&
              m['product_id'] == null &&
              m['product_family_id'] == null,
        )
        .firstOrNull;
    if (found == null) throw StateError('No account is mapped to $role.');
    return found['account_id'] as Object;
  }

  final today = businessToday();
  String date(DateTime d) => d.toIso8601String().split('T').first;
  final values = <String, String>{};
  for (final old in tutorialOldInvoices) {
    final found = tutorialOldEntry(
      await read('/accounting/entries', {'q': old.number, 'limit': 50}),
      old.number,
    );
    Map entry;
    if (found != null) {
      entry = await read('/accounting/entries/${found['id']}') as Map;
    } else {
      final customer = tutorialRecords(
        await read('/customers', {'q': old.customer, 'limit': 20}),
      ).where((c) => c['code'] == old.customer).firstOrNull;
      if (customer == null) {
        throw StateError(
          'Customer ${old.customer} of the demo data is missing.',
        );
      }
      final journal = tutorialRecords(await read('/accounting/journals'))
          .where((j) => j['kind'] == 'opening' && j['active'] == true)
          .firstOrNull;
      if (journal == null) throw StateError('There is no opening journal.');
      entry = await post('/accounting/entries', {
        'journal_id': journal['id'],
        // The day the company starts: the books of before are in the old program.
        'entry_date': date(today),
        'reference': old.number,
        'memo': _memo[host.languageCode] ?? _memo['en'],
        'lines': [
          {
            'account_id': await account('receivable'),
            'label': old.number,
            'debit': old.amount,
            'partner_type': 'customer',
            'partner_id': customer['id'],
            'due_date': date(
              DateTime(today.year, today.month, today.day - old.daysLate),
            ),
          },
          {
            'account_id': await account('opening_balance'),
            'label': old.number,
            'credit': old.amount,
          },
        ],
      });
    }
    if (entry['status'] == 'draft') {
      entry = await post('/accounting/entries/${entry['id']}/post', const {});
    }
    if (old == tutorialLateInvoice) {
      values['lateCustomerId'] = tutorialEntryCustomer(entry) ?? '';
    }
  }
  return values;
}

/// Imports a statement in which Bêta pays a part of its old invoice. Like many real payers they
/// type the number themselves, without a payment reference.
Future<void> deliverTutorialPartPayment(ActionHost host) async {
  final account = tutorialRecords(
    (await host.dio.get<Object?>('/api/v1/accounting/bank-accounts')).data,
  ).where(tutorialBankAccount).firstOrNull;
  if (account == null) throw StateError('Add a bank account in EUR first.');
  await host.dio.post<Object?>(
    '/api/v1/accounting/bank-statements',
    queryParameters: {'filename': tutorialPartPaymentFile},
    data: buildTutorialStatement(
      iban: '${account['iban']}',
      currency: 'EUR',
      opening: Decimal.tryParse('${account['last_balance']}') ?? Decimal.zero,
      amount: tutorialPartPayment,
      payer: 'Bêta Industrie SA',
      message: 'Acompte ${tutorialLateInvoice.number}',
      invoiceNumber: tutorialLateInvoice.number,
      day: businessToday(),
    ),
    options: Options(contentType: 'application/octet-stream'),
  );
}

/// Whether the payments of the story can arrive on this bank account.
bool tutorialBankAccount(Map account) =>
    account['active'] == true && account['currency'] == 'EUR';
