import 'dart:convert';

import 'package:decimal/decimal.dart';
import 'package:dio/dio.dart';

import '../../shared/format.dart' show businessToday;
import 'model.dart';

/// The name of the simulated statement in which invoice [invoiceNumber] is paid. The list of
/// statements shows it, so a step can tell whether the statement was already delivered.
String tutorialStatementFile(String invoiceNumber) =>
    'tutorial-$invoiceNumber.xml';

String _xml(String text) =>
    const HtmlEscape(HtmlEscapeMode.element).convert(text);

/// A CAMT.053 statement of [iban] on [day] with one movement: [payer] pays [amount], with the
/// payment [reference] of the invoice, or with a [message] they typed themselves.
String buildTutorialStatement({
  required String iban,
  required String currency,
  required Decimal opening,
  required Decimal amount,
  required String payer,
  String reference = '',
  String? message,
  required String invoiceNumber,
  required DateTime day,
}) {
  final date = day.toIso8601String().split('T').first;
  String balance(String code, Decimal value) =>
      '<Bal><Tp><CdOrPrtry><Cd>$code</Cd></CdOrPrtry></Tp>'
      '<Amt Ccy="$currency">${value.abs().toStringAsFixed(2)}</Amt>'
      '<CdtDbtInd>${value < Decimal.zero ? 'DBIT' : 'CRDT'}</CdtDbtInd>'
      '<Dt><Dt>$date</Dt></Dt></Bal>';
  return '<?xml version="1.0" encoding="UTF-8"?>\n'
      '<Document xmlns="urn:iso:std:iso:20022:tech:xsd:camt.053.001.08"><BkToCstmrStmt>'
      '<GrpHdr><MsgId>TUT-${_xml(invoiceNumber)}</MsgId></GrpHdr>'
      '<Stmt><Id>TUT-${_xml(invoiceNumber)}</Id>'
      '<Acct><Id><IBAN>${_xml(iban)}</IBAN></Id><Ccy>$currency</Ccy></Acct>'
      '${balance('OPBD', opening)}${balance('CLBD', opening + amount)}'
      '<Ntry><Amt Ccy="$currency">${amount.toStringAsFixed(2)}</Amt>'
      '<CdtDbtInd>CRDT</CdtDbtInd><Sts><Cd>BOOK</Cd></Sts>'
      '<BookgDt><Dt>$date</Dt></BookgDt>'
      '<AcctSvcrRef>TUT-${_xml(invoiceNumber)}</AcctSvcrRef>'
      '<NtryDtls><TxDtls><RltdPties><Dbtr><Nm>${_xml(payer)}</Nm></Dbtr></RltdPties>'
      '<RmtInf>${message == null ? '<Strd><CdtrRefInf><Ref>${_xml(reference)}</Ref></CdtrRefInf></Strd>' : '<Ustrd>${_xml(message)}</Ustrd>'}</RmtInf>'
      '</TxDtls></NtryDtls></Ntry></Stmt></BkToCstmrStmt></Document>\n';
}

/// Imports a statement in which the customer pays the invoice of the story, into the company's own
/// bank account. The request is the one the Import statement button of the Bank screen sends.
Future<void> deliverTutorialStatement(ActionHost host) async {
  final path = host.context.resolve('/api/v1/customer-invoices/{invoiceId}');
  if (path == null) throw StateError('Post the customer invoice first.');
  final invoice = (await host.dio.get<Object?>(path)).data as Map;
  final document = invoice['document'] as Map;
  final amount = Decimal.tryParse('${document['amount_due']}');
  if (amount == null || amount <= Decimal.zero) {
    throw StateError('Nothing is open on this invoice.');
  }
  final accounts = (await host.dio.get<Object?>(
    '/api/v1/accounting/bank-accounts',
  )).data;
  final account = accounts is List
      ? accounts
            .whereType<Map>()
            .where(
              (a) =>
                  a['active'] == true && a['currency'] == document['currency'],
            )
            .firstOrNull
      : null;
  if (account == null) {
    throw StateError('Add a bank account in ${document['currency']} first.');
  }
  final number = '${document['number']}';
  await host.dio.post<Object?>(
    '/api/v1/accounting/bank-statements',
    queryParameters: {'filename': tutorialStatementFile(number)},
    data: buildTutorialStatement(
      iban: '${account['iban']}',
      currency: '${document['currency']}',
      opening: Decimal.tryParse('${account['last_balance']}') ?? Decimal.zero,
      amount: amount,
      payer: '${document['customer_name']}',
      reference: '${invoice['payment_reference'] ?? number}',
      invoiceNumber: number,
      day: businessToday(),
    ),
    options: Options(contentType: 'application/octet-stream'),
  );
}
