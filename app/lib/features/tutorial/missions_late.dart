import 'model.dart';
import 'simulated_orders.dart';
import 'simulated_receivables.dart';

/// The row of Bêta in the aged balances.
const _row = 'acc-aged-Bêta Industrie SA';

/// Both old invoices, posted and not reversed.
bool _inTheBooks(Object? entries) =>
    entries is List &&
    entries.length == tutorialOldInvoices.length &&
    entries.every((e) => e is Map && e['status'] == 'posted');

/// The customers of the aged balances, and not the suppliers.
const _customers = OnApi(
  'GET',
  '/accounting/aged-balances',
  query: {'partner_type': 'customer'},
);

/// The statement with the payment of Bêta, and nothing left to do on it.
bool _booked(Object? statement) =>
    statement is Map &&
    statement['file_name'] == tutorialPartPaymentFile &&
    statement['open_lines'] == 0;

/// Chapter 45: who pays too late, a reminder by mail, and a payment of a part.
final lateMission = Mission(
  id: 'late',
  steps: [
    MissionStep(
      id: 'needs',
      probe: Probe(
        '/api/v1/accounting/bank-accounts',
        done: (json, _) => tutorialRecords(json).any(tutorialBankAccount),
      ),
    ),
    MissionStep(
      id: 'old',
      hasHint: true,
      completion: const ActionCompletion(enterTutorialOldInvoices),
      probe: Probe(
        '/api/v1/accounting/entries',
        query: const {'q': 'F-01', 'limit': 200},
        expand: (json, _) => [
          for (final old in tutorialOldInvoices)
            if (tutorialOldEntry(json, old.number) case final entry?)
              '/api/v1/accounting/entries/${entry['id']}',
        ],
        done: (json, _) => _inTheBooks(json),
        capture: (json, _) => {
          for (final e in json! as List)
            if ((e as Map)['reference'] == tutorialLateInvoice.number)
              'lateCustomerId': tutorialEntryCustomer(e) ?? '',
        },
      ),
    ),
    const MissionStep(
      id: 'aged',
      hasHint: true,
      route: '/accounting',
      targets: ['acc-aged-customers', 'accounting-segment-aged'],
      completion: _customers,
    ),
    const MissionStep(id: 'read', hasHint: true, dimmed: false),
    const MissionStep(
      id: 'pdf',
      hasHint: true,
      route: '/accounting',
      targets: ['acc-statement-pdf', _row, 'accounting-segment-aged'],
      completion: OnApi(
        'GET',
        '/accounting/customer-statements/{lateCustomerId}/pdf',
      ),
    ),
    const MissionStep(
      id: 'mail',
      hasHint: true,
      route: '/accounting',
      targets: [
        'acc-statement-send',
        'acc-statement-mail',
        _row,
        'accounting-segment-aged',
      ],
      completion: OnApi(
        'POST',
        '/accounting/customer-statements/{lateCustomerId}/send',
      ),
    ),
    MissionStep(
      id: 'pays',
      hasHint: true,
      completion: ActionCompletion((host) async {
        await deliverTutorialPartPayment(host);
        return const {};
      }),
      probe: Probe(
        '/api/v1/accounting/bank-statements',
        done: (json, _) =>
            tutorialRecords(json)
                .any((s) => s['file_name'] == tutorialPartPaymentFile),
      ),
    ),
    MissionStep(
      id: 'book',
      hasHint: true,
      // The proposal next to the button is what the learner has to read.
      dimmed: false,
      route: '/accounting',
      targets: const [
        'acc-bank-confirm',
        'acc-bank-statement',
        'accounting-segment-bank',
      ],
      // The screen reads the statement again after each change.
      completion: OnApi(
        'GET',
        '/accounting/bank-statements/[^/]+',
        predicate: (json, _) => json is Map && _booked(json['statement']),
      ),
      probe: Probe(
        '/api/v1/accounting/bank-statements',
        done: (json, _) => tutorialRecords(json).any(_booked),
      ),
    ),
    const MissionStep(
      id: 'again',
      hasHint: true,
      route: '/accounting',
      targets: ['acc-aged-customers', 'accounting-segment-aged'],
      completion: _customers,
    ),
    const MissionStep(id: 'done', hasHint: true),
  ],
);
