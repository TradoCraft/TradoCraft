import 'model.dart';
import 'simulated_orders.dart';

/// The motor of chapter 1, and how many of them go to the spare parts warehouse.
const _motor = 'MOT-3P-055';
const _asked = 6;

/// Enough free motors in one place of MAIN.
Map? _free(Object? stocks) =>
    [
          for (final json in tutorialRecords(stocks))
            ...tutorialRecords(json['items']),
        ]
        .where(
          (r) =>
              r['product_code'] == _motor &&
              (num.tryParse('${r['available']}') ?? 0) >= _asked,
        )
        .firstOrNull;

/// The transfer in the [detail] the server answers with, when it goes from MAIN to the spare parts.
Map? _transfer(Object? detail) {
  final t = detail is Map ? detail['transfer'] : null;
  return t is Map &&
          t['from_warehouse_code'] == 'MAIN' &&
          t['to_warehouse_code'] == tutorialPickWarehouse
      ? t
      : null;
}

/// How many motors are on the transfer; [field] is `quantity`, or a part of it.
num _motors(Object? detail, [String field = 'quantity']) =>
    tutorialRecords(detail is Map ? detail['lines'] : null)
        .where((l) => l['product_code'] == _motor)
        .fold(0, (sum, l) => sum + (num.tryParse('${l[field]}') ?? 0));

/// The transfer of this chapter among [details]: with motors, or still without goods.
Map? _ours(Object? details) => tutorialRecords(details)
    .where(
      (d) => switch (_transfer(d)?['status']) {
        'draft' => true,
        'in_transit' || 'done' => _motors(d) > 0,
        _ => false,
      },
    )
    .firstOrNull;

Map<String, String> _transferId(Object? detail) => {
  'transferId': '${_transfer(detail)?['id']}',
};

bool _sent(Object? detail, MissionContext _) =>
    const {'in_transit', 'done'}.contains(_transfer(detail)?['status']);

bool _done(Object? detail, MissionContext _) =>
    _transfer(detail)?['status'] == 'done';

/// The number that is asked for, or whatever was sent already.
bool _packed(Object? detail, MissionContext ctx) =>
    _motors(detail) == _asked || _motors(detail) > 0 && _sent(detail, ctx);

bool _partArrived(Object? detail, MissionContext ctx) =>
    _motors(detail, 'received_quantity') > 0 || _done(detail, ctx);

/// A step on the screen of the transfer: done when a [call] answers with a transfer that is as
/// [done] says.
MissionStep _onTransfer(
  String id, {
  required List<String> targets,
  required OnApi call,
  required bool Function(Object? detail, MissionContext ctx) done,
}) => MissionStep(
  id: id,
  hasHint: true,
  route: '/stock/transfers/{transferId}',
  targets: targets,
  completion: call,
  probe: Probe(
    '/api/v1/inventory/warehouse-transfers/{transferId}',
    done: done,
  ),
  // It can also leave or arrive in another way: with another number of motors than asked, or by a
  // call whose answer got lost. The screen then shows the transfer as it is now.
  recheckOn: const [
    OnApi('GET', '$_path/{transferId}'),
    OnApi('POST', '$_path/{transferId}/[^/]+'),
  ],
);

const _path = '/inventory/warehouse-transfers';

/// Chapter 35: motors go to the other warehouse, and arrive in two parts.
final transferMission = Mission(
  id: 'transfer',
  steps: [
    MissionStep(
      id: 'needs',
      probe: Probe(
        '/api/v1/inventory/warehouses',
        expand: (json, _) {
          final active = {
            for (final w in tutorialRecords(json))
              if (w['active'] == true) w['code']: w['id'],
          };
          return [
            if (active['MAIN'] != null && active[tutorialPickWarehouse] != null)
              '/api/v1/inventory/stock?q=$_motor&limit=200'
                  '&warehouse_id=${active['MAIN']}',
          ];
        },
        done: (json, _) => _free(json) != null,
        capture: (json, _) => {'motorId': '${_free(json)!['product_id']}'},
      ),
    ),
    MissionStep(
      id: 'create',
      hasHint: true,
      route: '/stock/transfers',
      targets: const ['transfer-create', 'transfer-new', 'stock-transfers'],
      completion: OnApi(
        'POST',
        _path,
        predicate: (json, _) => _transfer(json) != null,
      ),
      capture: _transferId,
      probe: Probe(
        '/api/v1$_path',
        query: const {'limit': 50},
        expand: (json, _) => [
          for (final t in tutorialRecords(json is Map ? json['items'] : null))
            if (_transfer({'transfer': t}) != null &&
                t['status'] != 'cancelled')
              '/api/v1$_path/${t['id']}',
        ],
        done: (json, _) => _ours(json) != null,
        capture: (json, _) => _transferId(_ours(json)),
      ),
    ),
    _onTransfer(
      'goods',
      targets: const ['goods-add', 'transfer-add'],
      call: OnApi('PUT', '$_path/{transferId}', predicate: _packed),
      done: _packed,
    ),
    _onTransfer(
      'send',
      targets: const ['transfer-confirm', 'transfer-send'],
      call: OnApi('POST', '$_path/{transferId}/send', predicate: _sent),
      done: _sent,
    ),
    const MissionStep(id: 'underway', route: '/stock/products/{motorId}'),
    _onTransfer(
      'part',
      targets: const ['transfer-receive'],
      call: OnApi(
        'POST',
        '$_path/{transferId}/receive',
        predicate: _partArrived,
      ),
      done: _partArrived,
    ),
    _onTransfer(
      'rest',
      targets: const ['transfer-all'],
      // What is lost or sent back is not on its way any more either.
      call: OnApi(
        'POST',
        '$_path/{transferId}/(receive|return|write-off)',
        predicate: _done,
      ),
      done: _done,
    ),
    const MissionStep(id: 'stock', route: '/stock/products/{motorId}'),
    const MissionStep(id: 'done'),
  ],
);
