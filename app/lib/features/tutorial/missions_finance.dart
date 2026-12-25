import 'model.dart';

/// Chapters 18 and 19: paying the supplier of the story, and reading the figures of the company.

/// The number of the supplier invoice that chapter 7 approves.
const tutorialSupplierInvoice = 'TUT-INV-001';

/// The approved supplier invoice of the story, once it is in the books.
Map? _supplierInvoice(Object? json) {
  final items = json is Map ? json['items'] : json;
  if (items is! List) return null;
  return items
      .whereType<Map>()
      .where(
        (i) =>
            i['invoice_number'] == tutorialSupplierInvoice &&
            i['status'] == 'approved' &&
            i['payment_state'] != null,
      )
      .firstOrNull;
}

const _supplierInvoices = {'q': tutorialSupplierInvoice, 'limit': 20};

/// Whether payment run [run] pays the supplier invoice of the story.
bool _paysInvoice(Object? run, MissionContext ctx) {
  final payments = run is Map ? run['payments'] : null;
  return payments is List &&
      payments.whereType<Map>().any(
        (p) =>
            p['removed'] != true &&
            p['items'] is List &&
            (p['items'] as List).whereType<Map>().any(
              (i) => i['invoice_id'] == ctx.values['supplierInvoiceId'],
            ),
      );
}

/// Chapter 18: the supplier's bank account, checked by a second person, and a payment run that is
/// approved. It ends there: only a live environment makes the file for the bank (ADR 0135).
final payingMission = Mission(
  id: 'paying',
  steps: [
    MissionStep(
      id: 'needs',
      probe: Probe(
        '/api/v1/supplier-invoices',
        query: _supplierInvoices,
        done: (json, _) => _supplierInvoice(json) != null,
        capture: (json, _) {
          final i = _supplierInvoice(json);
          return i == null
              ? const {}
              : {
                  'supplierInvoiceId': '${i['id']}',
                  'supplierId': '${i['supplier_id']}',
                };
        },
      ),
    ),
    MissionStep(
      id: 'account',
      hasHint: true,
      route: '/finance',
      targets: const [
        'sba-save',
        'sba-add',
        'finance-segment-supplier-bank-accounts',
      ],
      completion: const OnApi(
        'PUT',
        '/finance/suppliers/{supplierId}/bank-account',
      ),
      probe: Probe(
        '/api/v1/finance/suppliers/{supplierId}/bank-account',
        done: (json, _) => json is Map && json['iban'] != null,
      ),
    ),
    MissionStep(
      id: 'alone',
      hasHint: true,
      route: '/finance',
      targets: const [
        'fin-settings-save',
        'fin-payments-one-person',
        'finance-segment-settings',
      ],
      completion: OnApi(
        'PUT',
        '/finance/settings',
        predicate: (json, _) =>
            json is Map && json['payments_one_person'] == true,
      ),
      probe: Probe(
        '/api/v1/finance/settings',
        done: (json, _) => json is Map && json['payments_one_person'] == true,
      ),
    ),
    MissionStep(
      id: 'check',
      route: '/finance',
      targets: const ['sba-confirm', 'finance-segment-supplier-bank-accounts'],
      completion: const OnApi(
        'POST',
        '/finance/suppliers/{supplierId}/bank-account/confirm',
      ),
      probe: Probe(
        '/api/v1/finance/suppliers/{supplierId}/bank-account',
        done: (json, _) => json is Map && json['confirmed_at'] != null,
      ),
    ),
    MissionStep(
      id: 'prepare',
      hasHint: true,
      route: '/finance',
      targets: const [
        'pay-new-save',
        'pay-new',
        'finance-segment-payment-runs',
      ],
      completion: OnApi(
        'POST',
        '/finance/payment-runs',
        predicate: (json, ctx) => json is Map && _paysInvoice(json['run'], ctx),
      ),
      probe: Probe(
        '/api/v1/supplier-invoices/{supplierInvoiceId}',
        done: (json, _) =>
            json is Map &&
            const {'in_payment', 'paid'}.contains(json['payment_state']),
      ),
    ),
    MissionStep(
      id: 'approve',
      route: '/finance',
      targets: const ['pay-approve', 'finance-segment-payment-runs'],
      completion: const OnApi(
        'POST',
        '/finance/payment-runs/[^/]+/approve',
        predicate: _paysInvoice,
      ),
      // The run of the invoice is among the newest ones, which are listed first.
      probe: Probe(
        '/api/v1/finance/payment-runs',
        expand: (json, _) => [
          if (json is List)
            for (final r in json.whereType<Map>())
              if (const {
                'approved',
                'exported',
                'executed',
              }.contains(r['status']))
                '/api/v1/finance/payment-runs/${r['id']}',
        ],
        done: (json, ctx) =>
            json is List && json.any((r) => _paysInvoice(r, ctx)),
      ),
    ),
    // Without a highlight, so that the approved run stays readable.
    const MissionStep(id: 'file', hasHint: true, route: '/finance'),
    const MissionStep(
      id: 'state',
      route: '/finance',
      targets: ['finance-segment-invoices'],
    ),
    const MissionStep(id: 'done'),
  ],
);

/// Finished when the financial report [kind] was shown.
OnApi _showsReport(String kind) => OnApi(
  'GET',
  '/accounting/reports/statement',
  predicate: (json, _) => json is Map && json['kind'] == kind,
);

/// Chapter 19: profit and loss, the entries behind an amount, the balance sheet, the cash flow and
/// what is owed to suppliers.
final figuresMission = Mission(
  id: 'figures',
  steps: [
    MissionStep(
      id: 'needs',
      probe: Probe(
        '/api/v1/customer-invoices',
        query: const {'kind': 'invoice', 'status': 'posted', 'limit': 50},
        // A payment state is there once an invoice is in the books.
        done: (json, _) {
          final items = json is Map ? json['items'] : json;
          return items is List &&
              items.whereType<Map>().any((i) => i['payment_state'] != null);
        },
      ),
    ),
    MissionStep(
      id: 'profit',
      route: '/accounting',
      targets: const ['acc-report-profit_loss', 'accounting-segment-reports'],
      completion: _showsReport('profit_loss'),
    ),
    const MissionStep(id: 'margin', hasHint: true),
    const MissionStep(
      id: 'behind',
      hasHint: true,
      completion: OnRoute('/accounting/accounts/[^/]+/ledger'),
    ),
    MissionStep(
      id: 'balance',
      route: '/accounting',
      targets: const ['acc-report-balance_sheet', 'accounting-segment-reports'],
      completion: _showsReport('balance_sheet'),
    ),
    const MissionStep(id: 'sides', hasHint: true),
    MissionStep(
      id: 'cash',
      route: '/accounting',
      targets: const ['acc-report-cash_flow', 'accounting-segment-reports'],
      completion: _showsReport('cash_flow'),
    ),
    const MissionStep(id: 'moved'),
    MissionStep(
      id: 'aged',
      hasHint: true,
      route: '/accounting',
      targets: const ['acc-aged-suppliers', 'accounting-segment-aged'],
      completion: OnApi(
        'GET',
        '/accounting/aged-balances',
        predicate: (json, _) =>
            json is Map &&
            json['partners'] is List &&
            (json['partners'] as List).whereType<Map>().any(
              (p) => p['partner_type'] == 'supplier',
            ),
      ),
    ),
    const MissionStep(id: 'done'),
  ],
);
