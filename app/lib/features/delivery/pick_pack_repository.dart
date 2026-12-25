import 'dart:typed_data';

import 'package:dio/dio.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/api.dart';
import '../../shared/photos.dart' show newClientId;

/// Pick lists and packages (ADR 0144) as the screens need them. Online only: every confirmation
/// goes to the server at once, which answers with the list or the packages as they are then.
/// Sending the same confirmation again is harmless, so a request whose answer got lost can be
/// repeated.
class PickPackRepository {
  const PickPackRepository(this._api, this._dio);

  final TradocraftApi _api;
  final Dio _dio;

  // ---- pick lists ----

  Future<PickListPage> lists({
    String? q,
    String? status,
    bool mine = false,
    int? limit,
    int? offset,
  }) => _api.delivery.listLists(
    q: q,
    status: status,
    mine: mine ? true : null,
    limit: limit,
    offset: offset,
  );

  /// The planned delivery notes a wave can be made of.
  Future<List<PickCandidate>> candidates({
    String? warehouseId,
    String? zone,
    String? carrier,
    DateTime? from,
    DateTime? to,
  }) => _api.delivery.candidates(
    warehouseId: warehouseId,
    zone: zone,
    carrier: carrier,
    plannedFrom: from,
    plannedTo: to,
  );

  /// Makes the pick lists of a wave.
  Future<List<PickListSummary>> create(CreatePickListsInput input) =>
      _api.delivery.createLists(body: input);

  Future<PickList> list(String id) => _api.delivery.getList(id: id);

  /// Says who picks the list; null: nobody in particular.
  Future<PickList> assign(String id, String? userId) =>
      _api.delivery.assignList(
        id: id,
        body: AssignPickListInput(userId: userId),
      );

  Future<PickList> close(String id) => _api.delivery.closeList(id: id);

  Future<PickList> confirm(
    String listId,
    String lineId,
    ConfirmPickInput input,
  ) => _api.delivery.confirmPick(id: listId, lineId: lineId, body: input);

  // ---- packages ----

  Future<Packing> packing(String noteId) =>
      _api.delivery.getPacking(id: noteId);

  /// Adds a package. The caller keeps [id] to repeat a request whose answer got lost.
  Future<Packing> addPackage(String noteId, {String? id}) =>
      _api.delivery.createPackage(
        id: noteId,
        body: DeliveryPackageInput(id: id ?? newClientId()),
      );

  Future<Packing> updatePackage(
    String noteId,
    String packageId,
    DeliveryPackageInput input,
  ) => _api.delivery.updatePackage(
    id: noteId,
    packageId: packageId,
    body: input,
  );

  Future<Packing> removePackage(String noteId, String packageId) =>
      _api.delivery.deletePackage(id: noteId, packageId: packageId);

  /// Sets how much of a line is in a package; 0 takes it out. [expected] is what the screen shows
  /// in it now: refused when somebody else packed meanwhile.
  Future<Packing> pack(
    String noteId,
    String packageId,
    String lineId,
    String quantity, {
    required String expected,
  }) => _api.delivery.packLine(
    id: noteId,
    packageId: packageId,
    lineId: lineId,
    body: PackQuantityInput(quantity: quantity, expectedQuantity: expected),
  );

  Future<DeliveryNote> ship(
    String noteId, {
    required String carrier,
    required String trackingNumber,
  }) => _api.delivery.shipNote(
    id: noteId,
    body: ShipDeliveryInput(carrier: carrier, trackingNumber: trackingNumber),
  );

  /// The packing slips of all packages, one per page.
  Future<Uint8List> packingSlips(String noteId) =>
      _pdf('/api/v1/deliveries/$noteId/packing-slips');

  /// The labels of the packages, or of one; [size] is one of [packageLabelSizes].
  Future<Uint8List> packageLabels(
    String noteId, {
    required String size,
    String? packageId,
  }) => _pdf('/api/v1/deliveries/$noteId/package-labels', {
    'size': size,
    'package_id': ?packageId,
  });

  Future<Uint8List> _pdf(String path, [Map<String, dynamic>? query]) async =>
      Uint8List.fromList(
        await downloadBytes(_dio, path, queryParameters: query),
      );
}

/// The sizes a package label can be printed in, in millimetres.
const packageLabelSizes = ['100x150', '100x50'];

final pickPackRepositoryProvider = Provider<PickPackRepository>(
  (ref) => PickPackRepository(ref.watch(apiProvider), ref.watch(dioProvider)),
);
