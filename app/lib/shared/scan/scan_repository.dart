import 'dart:typed_data';

import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/api.dart';

/// What scanned codes are, and labels to print (ADR 0124).
class ScanRepository {
  const ScanRepository(this._api, this._dio);

  final TradocraftApi _api;
  final Dio _dio;

  /// What [code] is in the company: every match, the parts of a GS1 code, and a problem.
  Future<ScanResult> resolve(String code) => _api.inventory.scan(code: code);

  /// A PDF of labels: [items] are `(kind, id, copies)`, kind one of `location`, `lot`,
  /// `serial_unit`, `product`; [size] `62x29`, `57x32`, `100x50`, `100x150` or `a4`.
  Future<Uint8List> labels(
    List<({String kind, String id, int copies})> items, {
    String size = '100x50',
  }) async {
    final r = await _dio.post<List<int>>(
      '/api/v1/inventory/labels',
      data: {
        'size': size,
        'items': [
          for (final i in items)
            {'kind': i.kind, 'id': i.id, 'copies': i.copies},
        ],
      },
      options: Options(responseType: ResponseType.bytes),
    );
    return Uint8List.fromList(r.data ?? const []);
  }
}

final scanRepositoryProvider = Provider<ScanRepository>(
  (ref) => ScanRepository(ref.watch(apiProvider), ref.watch(dioProvider)),
);

/// The label sizes the server prints.
const labelSizes = ['62x29', '57x32', '100x50', '100x150', 'a4'];
