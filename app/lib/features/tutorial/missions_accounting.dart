import 'model.dart';
import 'simulated_statement.dart';

/// Chapters 15 to 17: delivering and invoicing the order of chapter 12, starting the books, and
/// getting the invoice paid.

/// The customer reference of the order of chapter 12.
const tutorialOrderReference = 'TUT-PO-1';

Map? _first(Object? json, bool Function(Map) test) {
  final items = json is Map ? json['items'] : json;
  if (items is! List) return null;
  return items.whereType<Map>().where(test).firstOrNull;
}

/// The order of the story once it can be delivered (or was).
Map? _deliverableOrder(Object? json) => _first(
  json,
  (o) =>
      o['customer_reference'] == tutorialOrderReference &&
      const {
        'ready_for_shipping',
        'partially_shipped',
        'shipped',
        'closed',
      }.contains(o['status']),
);

/// Whether stock is reserved for every line of the order, or was already shipped.
bool _allReserved(Object? json) {
  final lines = json is Map ? json['lines'] : null;
  return lines is List &&
      lines.isNotEmpty &&
      lines.every(
        (l) =>
            l is Map && const {'reserved', 'not_stocked'}.contains(l['state']),
      );
}

num _number(Object? value) => num.tryParse('$value') ?? 0;

bool _fullyReserved(Map line) =>
    _number(line['reserved']) > 0 &&
    _number(line['reserved']) + _number(line['consumed']) >=
        _number(line['ordered']);

Map? _delivery(Object? json) => _first(
  json,
  (d) => d['status'] != 'cancelled' && ((d['line_count'] as num?) ?? 0) > 0,
);

/// The invoice document in the answer of a customer invoice call.
Map? _document(Object? json) {
  final d = json is Map ? json['document'] : null;
  return d is Map ? d : null;
}

Map? _invoiceOfDelivery(Object? json, MissionContext ctx) => _first(
  json,
  (d) =>
      d['kind'] == 'invoice' &&
      d['delivery_note_id'] == ctx.values['deliveryId'],
);

bool _forOrderCustomer(Map d) =>
    '${d['customer_name']}'.toLowerCase().contains('brightwheel');

/// The posted invoice to the customer of the story.
Map? _postedInvoice(Object? json) => _first(
  json,
  (d) =>
      d['kind'] == 'invoice' && d['status'] == 'posted' && _forOrderCustomer(d),
);

Map<String, String> _invoiceCapture(Object? json, MissionContext _) {
  final d = _postedInvoice(json);
  return d == null
      ? const {}
      : {'invoiceId': '${d['id']}', 'invoiceNumber': '${d['number']}'};
}

const _postedInvoices = {'kind': 'invoice', 'status': 'posted', 'limit': 50};

/// Chapter 15: reserve the conveyors of the order, ship them, and invoice what was shipped.
final deliveringMission = Mission(
  id: 'delivering',
  steps: [
    MissionStep(
      id: 'needs',
      probe: Probe(
        '/api/v1/orders',
        query: const {'q': tutorialOrderReference, 'limit': 20},
        done: (json, _) => _deliverableOrder(json) != null,
        capture: (json, _) {
          final o = _deliverableOrder(json);
          return o == null ? const {} : {'orderId': '${o['id']}'};
        },
      ),
    ),
    const MissionStep(
      id: 'openOrder',
      route: '/orders/{orderId}',
      completion: OnRoute('/orders/{orderId}'),
    ),
    MissionStep(
      id: 'reserve',
      hasHint: true,
      route: '/orders/{orderId}',
      targets: const ['order-stock-reserve'],
      completion: OnApi(
        'PUT',
        '/inventory/order-lines/[^/]+/reservation',
        // Releasing is the same call, and does not count.
        predicate: (json, _) => json is Map && _fullyReserved(json),
      ),
      capture: (json) =>
          json is Map ? {'cartId': '${json['product_id']}'} : const {},
      probe: Probe(
        '/api/v1/inventory/orders/{orderId}/availability',
        done: (json, _) => _allReserved(json),
        capture: (json, _) {
          final line = (json! as Map)['lines'][0] as Map;
          return {'cartId': '${line['product_id']}'};
        },
      ),
    ),
    MissionStep(
      id: 'plan',
      route: '/orders/{orderId}',
      targets: const ['new-delivery'],
      completion: OnApi(
        'POST',
        '/orders/{orderId}/deliveries',
        predicate: (json, _) =>
            json is Map &&
            json['lines'] is List &&
            (json['lines'] as List).isNotEmpty,
      ),
      capture: (json) =>
          json is Map ? {'deliveryId': '${json['id']}'} : const {},
      probe: Probe(
        '/api/v1/orders/{orderId}/deliveries',
        done: (json, _) => _delivery(json) != null,
        capture: (json, _) {
          final d = _delivery(json);
          return d == null ? const {} : {'deliveryId': '${d['id']}'};
        },
      ),
    ),
    MissionStep(
      id: 'ship',
      hasHint: true,
      route: '/delivery/{deliveryId}',
      targets: const ['delivery-ship'],
      completion: const OnApi('POST', '/deliveries/{deliveryId}/ship'),
      probe: Probe(
        '/api/v1/deliveries/{deliveryId}',
        done: (json, _) => json is Map && json['status'] == 'shipped',
      ),
    ),
    MissionStep(
      id: 'turnover',
      hasHint: true,
      route: '/products/{cartId}',
      targets: const ['product-turnover', 'product-edit'],
      completion: OnApi(
        'PUT',
        '/products/{cartId}',
        predicate: (json, _) =>
            json is Map && json['included_in_turnover'] != null,
      ),
      probe: Probe(
        '/api/v1/products/{cartId}',
        done: (json, _) => json is Map && json['included_in_turnover'] != null,
      ),
    ),
    MissionStep(
      id: 'draft',
      hasHint: true,
      route: '/finance',
      targets: const [
        'billing-save-draft',
        'billing-new',
        'finance-segment-customer-invoices',
      ],
      completion: OnApi(
        'POST',
        '/customer-invoices',
        predicate: (json, ctx) =>
            _document(json)?['delivery_note_id'] == ctx.values['deliveryId'],
      ),
      capture: (json) {
        final d = _document(json);
        return d == null ? const {} : {'invoiceId': '${d['id']}'};
      },
      probe: Probe(
        '/api/v1/customer-invoices',
        query: const {'kind': 'invoice', 'limit': 50},
        done: (json, ctx) => _invoiceOfDelivery(json, ctx) != null,
        capture: (json, ctx) {
          final d = _invoiceOfDelivery(json, ctx);
          return d == null ? const {} : {'invoiceId': '${d['id']}'};
        },
      ),
    ),
    MissionStep(
      id: 'post',
      hasHint: true,
      route: '/finance',
      targets: const ['billing-post', 'finance-segment-customer-invoices'],
      completion: const OnApi('POST', '/customer-invoices/{invoiceId}/post'),
      capture: (json) {
        final d = _document(json);
        return d == null ? const {} : {'invoiceNumber': '${d['number']}'};
      },
      probe: Probe(
        '/api/v1/customer-invoices/{invoiceId}',
        done: (json, _) => _document(json)?['status'] == 'posted',
        capture: (json, _) => {
          'invoiceNumber': '${_document(json)?['number']}',
        },
      ),
    ),
    const MissionStep(id: 'done'),
  ],
);

/// Chapter 16: a chart of accounts, automatic posting, and the entries of the documents so far.
final booksMission = Mission(
  id: 'books',
  steps: [
    MissionStep(
      id: 'needs',
      probe: Probe(
        '/api/v1/customer-invoices',
        query: _postedInvoices,
        done: (json, _) => _postedInvoice(json) != null,
        capture: _invoiceCapture,
      ),
    ),
    const MissionStep(
      id: 'open',
      route: '/accounting',
      completion: OnRoute('/accounting'),
    ),
    MissionStep(
      id: 'setup',
      hasHint: true,
      route: '/accounting',
      targets: const ['acc-setup', 'accounting-segment-posting'],
      completion: const OnApi('POST', '/accounting/setup'),
      probe: Probe(
        '/api/v1/accounting/account-mappings',
        done: (json, _) => json is List && json.isNotEmpty,
      ),
    ),
    MissionStep(
      id: 'automatic',
      route: '/accounting',
      targets: const ['acc-automatic-posting', 'accounting-segment-posting'],
      completion: OnApi(
        'PUT',
        '/accounting/settings',
        predicate: (json, _) =>
            json is Map && json['automatic_posting'] == true,
      ),
      probe: Probe(
        '/api/v1/accounting/settings',
        done: (json, _) => json is Map && json['automatic_posting'] == true,
      ),
    ),
    MissionStep(
      id: 'earlier',
      hasHint: true,
      route: '/accounting',
      targets: const [
        'acc-backfill-run',
        'acc-backfill',
        'accounting-segment-posting',
      ],
      completion: OnApi(
        'POST',
        '/accounting/backfill',
        predicate: (json, _) => json is Map && json['dry_run'] == false,
      ),
      probe: Probe(
        '/api/v1/accounting/entries',
        query: const {
          'source_type': 'customer_invoice',
          'source_id': '{invoiceId}',
          'limit': 1,
        },
        done: (json, _) => _first(json, (_) => true) != null,
      ),
    ),
    const MissionStep(
      id: 'entry',
      hasHint: true,
      route: '/accounting',
      targets: ['accounting-segment-entries'],
      completion: OnRoute('/accounting/entries/(?!new)[^/]+'),
    ),
    const MissionStep(id: 'read'),
    const MissionStep(id: 'done'),
  ],
);

/// Chapter 17: the bank account, a statement of the bank, and the invoice that is paid.
final bankMission = Mission(
  id: 'bank',
  steps: [
    MissionStep(
      id: 'needs',
      // Without a payment state the invoice is not in the books, and no payment can settle it.
      probe: Probe(
        '/api/v1/customer-invoices',
        query: _postedInvoices,
        done: (json, _) => _postedInvoice(json)?['payment_state'] != null,
        capture: _invoiceCapture,
      ),
    ),
    MissionStep(
      id: 'account',
      hasHint: true,
      route: '/accounting',
      targets: const [
        'acc-bank-account-save',
        'acc-bank-account-new',
        'acc-bank-accounts',
        'accounting-segment-bank',
      ],
      completion: const OnApi('POST', '/accounting/bank-accounts'),
      probe: Probe(
        '/api/v1/accounting/bank-accounts',
        done: (json, _) => _first(json, (a) => a['active'] == true) != null,
      ),
    ),
    MissionStep(
      id: 'statement',
      route: '/accounting',
      targets: const ['accounting-segment-bank'],
      completion: ActionCompletion((host) async {
        await deliverTutorialStatement(host);
        return const {};
      }),
      probe: Probe(
        '/api/v1/accounting/bank-statements',
        done: (json, ctx) =>
            _first(
              json,
              (s) =>
                  s['file_name'] ==
                  tutorialStatementFile('${ctx.values['invoiceNumber']}'),
            ) !=
            null,
      ),
    ),
    MissionStep(
      id: 'confirm',
      hasHint: true,
      route: '/accounting',
      targets: const [
        'acc-bank-confirm-all',
        'acc-bank-statement',
        'accounting-segment-bank',
      ],
      completion: OnApi(
        'POST',
        '/accounting/bank-statements/[^/]+/confirm',
        predicate: (json, _) =>
            json is Map &&
            json['statement'] is Map &&
            json['statement']['open_lines'] == 0,
      ),
      probe: Probe(
        '/api/v1/customer-invoices/{invoiceId}',
        done: (json, _) => _document(json)?['payment_state'] == 'paid',
      ),
      recheckOn: const [
        OnApi('POST', '/accounting/bank-lines/[^/]+/(book|link)'),
      ],
    ),
    const MissionStep(
      id: 'paid',
      route: '/finance',
      targets: ['finance-segment-customer-invoices'],
    ),
    const MissionStep(id: 'done'),
  ],
);
