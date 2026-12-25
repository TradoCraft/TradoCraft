import 'package:dio/dio.dart';

import 'model.dart';

/// The customer reference of the repeat order that chapter 20 simulates.
const tutorialRepeatReference = 'TUT-PO-2';

const _quantity = '2';

/// What chapter 20 keeps of [delivery], the planned delivery of the repeat order.
Map<String, String> repeatDeliveryValues(Map? delivery) => delivery == null
    ? const {}
    : {
        'packDeliveryId': '${delivery['id']}',
        'packNumber': '${delivery['number']}',
      };

/// The customer of the story orders two more conveyors: the quotation, the confirmed order, the
/// reservation and the planned delivery, with the requests that the screens of chapters 11, 12 and
/// 15 send. What an earlier attempt already made is used, so that it can be tried again.
Future<Map<String, String>> takeRepeatOrder(ActionHost host) async {
  final dio = host.dio;
  Future<Object?> get(String path, [Map<String, dynamic>? query]) async =>
      (await dio.get<Object?>('/api/v1$path', queryParameters: query)).data;
  Future<Object?> send(String method, String path, Object body) async =>
      (await dio.request<Object?>(
        '/api/v1$path',
        data: body,
        options: Options(method: method),
      )).data;
  Iterable<Map> items(Object? json) =>
      ((json is Map ? json['items'] : json) as List? ?? const [])
          .whereType<Map>();

  Map? withReference(Object? json, String reference) => items(json)
      .where(
        (o) =>
            o['customer_reference'] == reference && o['status'] != 'cancelled',
      )
      .firstOrNull;

  var order = withReference(
    await get('/orders', {'q': tutorialRepeatReference, 'limit': 20}),
    tutorialRepeatReference,
  );
  if (order == null) {
    final first = withReference(
      await get('/orders', {'q': 'TUT-PO-1', 'limit': 20}),
      'TUT-PO-1',
    );
    if (first == null) throw StateError('Finish chapter 12 first.');
    final quotation = await send('POST', '/quotations', {
      'customer_id': first['customer_id'],
      'lines': [
        {'product_id': host.context.values['cartId'], 'quantity': _quantity},
      ],
    }) as Map;
    await send('POST', '/quotations/${quotation['id']}/send', const {});
    final made = await send('POST', '/quotations/${quotation['id']}/convert', {
      'customer_reference': tutorialRepeatReference,
    }) as Map;
    order = made['order'] as Map;
  }
  final id = order['id'];
  if (order['status'] == 'draft') {
    order = (await send('POST', '/orders/$id/send', const {}) as Map)['order'];
  }
  if (order!['status'] == 'sent') {
    await send('POST', '/orders/$id/confirm', const {});
  }
  var delivery = items(await get('/orders/$id/deliveries'))
      .where((d) => d['status'] != 'cancelled')
      .firstOrNull;
  if (delivery == null) {
    final lines = (await get('/orders/$id') as Map)['lines'] as List;
    for (final line in lines.whereType<Map>()) {
      await send('PUT', '/inventory/order-lines/${line['id']}/reservation', {
        'quantity': '${line['quantity']}',
      });
    }
    delivery = await send('POST', '/orders/$id/deliveries', {
      'carrier': 'Parcel Express',
    }) as Map;
  }
  return repeatDeliveryValues(delivery);
}
