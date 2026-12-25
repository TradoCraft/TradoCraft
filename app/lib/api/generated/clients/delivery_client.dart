// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:dio/dio.dart';
import 'package:retrofit/retrofit.dart';

import '../models/assign_pick_list_input.dart';
import '../models/cancel_delivery_input.dart';
import '../models/confirm_pick_input.dart';
import '../models/create_delivery_input.dart';
import '../models/create_pick_lists_input.dart';
import '../models/delivery_note.dart';
import '../models/delivery_package_input.dart';
import '../models/delivery_page.dart';
import '../models/delivery_settings.dart';
import '../models/delivery_summary.dart';
import '../models/pack_quantity_input.dart';
import '../models/packing.dart';
import '../models/pick_candidate.dart';
import '../models/pick_list.dart';
import '../models/pick_list_page.dart';
import '../models/pick_list_summary.dart';
import '../models/serial_choice.dart';
import '../models/ship_delivery_input.dart';
import '../models/shipment_conversion.dart';
import '../models/shipment_conversion_input.dart';
import '../models/update_delivery_input.dart';

part 'delivery_client.g.dart';

@RestApi()
abstract class DeliveryClient {
  factory DeliveryClient(Dio dio, {String? baseUrl}) = _DeliveryClient;

  /// Delivery notes, newest planned date first.
  ///
  /// [status] - planned | shipped | cancelled.
  ///
  /// [q] - Searches the number, the order number, the customer name and the tracking number.
  ///
  /// [plannedFrom] - Planned on or after this day.
  ///
  /// [plannedTo] - Planned on or before this day.
  @GET('/api/v1/deliveries')
  Future<DeliveryPage> listNotes({
    @Query('status') String? status,
    @Query('q') String? q,
    @Query('customer_id') String? customerId,
    @Query('planned_from') DateTime? plannedFrom,
    @Query('planned_to') DateTime? plannedTo,
    @Query('limit') int? limit,
    @Query('offset') int? offset,
  });

  /// One delivery note with its lines.
  @GET('/api/v1/deliveries/{id}')
  Future<DeliveryNote> getNote({
    @Path('id') required String id,
  });

  /// Changes a planned delivery note: date, carrier, address, notes and lines.
  ///
  /// The lines stay as they are while the note is being picked or packed (409,.
  /// `delivery_note_being_picked`, `delivery_note_packed`); sending them unchanged is fine.
  @PUT('/api/v1/deliveries/{id}')
  Future<DeliveryNote> updateNote({
    @Path('id') required String id,
    @Body() required UpdateDeliveryInput body,
  });

  /// Cancels a planned delivery note. A shipped note cannot be cancelled.
  @POST('/api/v1/deliveries/{id}/cancel')
  Future<DeliveryNote> cancelNote({
    @Path('id') required String id,
    @Body() required CancelDeliveryInput body,
  });

  /// The serial units that are in stock at the location of a line of a planned note: what can be.
  /// chosen as its serial number.
  ///
  /// [q] - Part of the serial number.
  @GET('/api/v1/deliveries/{id}/lines/{line_id}/serial-units')
  Future<List<SerialChoice>> serialChoices({
    @Path('id') required String id,
    @Path('line_id') required String lineId,
    @Query('q') String? q,
  });

  /// The labels of the packages of a delivery note as a PDF, one per page: the address, which.
  /// package it is, and its SSCC (or its number) to scan.
  ///
  /// [packageId] - Only this package; default: every package of the delivery note.
  ///
  /// [lang] - ISO 639-1 code; default: the language of the customer.
  ///
  /// [size] - Labels only: `100x150` (default) or `100x50` millimetres, one label per page.
  @GET('/api/v1/deliveries/{id}/package-labels')
  Future<void> packageLabels({
    @Path('id') required String id,
    @Query('package_id') String? packageId,
    @Query('lang') String? lang,
    @Query('size') String? size,
  });

  /// Adds an empty package to a planned delivery note.
  @POST('/api/v1/deliveries/{id}/packages')
  Future<Packing> createPackage({
    @Path('id') required String id,
    @Body() required DeliveryPackageInput body,
  });

  /// Changes the type, weight, size and SSCC of a package; what is omitted is cleared.
  @PUT('/api/v1/deliveries/{id}/packages/{package_id}')
  Future<Packing> updatePackage({
    @Path('id') required String id,
    @Path('package_id') required String packageId,
    @Body() required DeliveryPackageInput body,
  });

  /// Removes a package; what was in it is to be packed again.
  @DELETE('/api/v1/deliveries/{id}/packages/{package_id}')
  Future<Packing> deletePackage({
    @Path('id') required String id,
    @Path('package_id') required String packageId,
  });

  /// Sets how much of a line of the delivery note is in a package. It sets, and does not add; with.
  /// `expected_quantity` it does not overwrite what somebody else packed meanwhile. The packages together never hold more than the line.
  ///
  /// [lineId] - The line of the delivery note.
  @PUT('/api/v1/deliveries/{id}/packages/{package_id}/lines/{line_id}')
  Future<Packing> packLine({
    @Path('id') required String id,
    @Path('package_id') required String packageId,
    @Path('line_id') required String lineId,
    @Body() required PackQuantityInput body,
  });

  /// The packages of a delivery note and what is still to pack.
  @GET('/api/v1/deliveries/{id}/packing')
  Future<Packing> getPacking({
    @Path('id') required String id,
  });

  /// The packing slips of a delivery note as a PDF: what is in each package, one per page.
  ///
  /// [packageId] - Only this package; default: every package of the delivery note.
  ///
  /// [lang] - ISO 639-1 code; default: the language of the customer.
  ///
  /// [size] - Labels only: `100x150` (default) or `100x50` millimetres, one label per page.
  @GET('/api/v1/deliveries/{id}/packing-slips')
  Future<void> packingSlips({
    @Path('id') required String id,
    @Query('package_id') String? packageId,
    @Query('lang') String? lang,
    @Query('size') String? size,
  });

  /// The delivery note as a PDF. A planned note is a preview; a shipped one is the final document.
  ///
  /// [lang] - ISO 639-1 code; default: the language of the customer.
  @GET('/api/v1/deliveries/{id}/pdf')
  Future<void> deliveryPdf({
    @Path('id') required String id,
    @Query('lang') String? lang,
  });

  /// Ships a planned delivery note: the goods leave the stock (consuming the reservations of the.
  /// order) and the order becomes `partially_shipped`, or `shipped` once everything is delivered.
  /// Refused while lines are still to be picked on a pick list (409, `delivery_note_being_picked`),.
  /// and while a note with packages is not packed completely (409, `delivery_note_not_packed`).
  @POST('/api/v1/deliveries/{id}/ship')
  Future<DeliveryNote> shipNote({
    @Path('id') required String id,
    @Body() required ShipDeliveryInput body,
  });

  /// Records the verified conversion of an order line that shipped before conversions were frozen.
  /// at shipment. Such a line cannot be invoiced until its ordered quantity is known in the stock.
  /// unit it shipped in; the operator states it, with a note on how it was verified. Once recorded.
  /// (or frozen by a shipment) the conversion cannot be changed.
  ///
  /// [id] - The order line.
  @PUT('/api/v1/delivery/order-lines/{id}/shipment-conversion')
  Future<ShipmentConversion> recordShipmentConversion({
    @Path('id') required String id,
    @Body() required ShipmentConversionInput body,
  });

  /// The delivery settings of the company.
  @GET('/api/v1/delivery/settings')
  Future<DeliverySettings> getSettings();

  /// Changes the delivery settings. Audited.
  @PUT('/api/v1/delivery/settings')
  Future<DeliverySettings> putSettings({
    @Body() required DeliverySettings body,
  });

  /// The delivery notes of one order.
  @GET('/api/v1/orders/{id}/deliveries')
  Future<List<DeliverySummary>> listForOrder({
    @Path('id') required String id,
  });

  /// Plans a delivery for an order: a note with lines proposed from the order's reservations.
  @POST('/api/v1/orders/{id}/deliveries')
  Future<DeliveryNote> createNote({
    @Path('id') required String id,
    @Body() required CreateDeliveryInput body,
  });

  /// Pick lists, newest first.
  ///
  /// [status] - open | completed | cancelled.
  ///
  /// [mine] - Only the lists assigned to the user.
  ///
  /// [q] - Searches the number, the wave number and the numbers of the delivery notes.
  @GET('/api/v1/pick-lists')
  Future<PickListPage> listLists({
    @Query('status') String? status,
    @Query('warehouse_id') String? warehouseId,
    @Query('mine') bool? mine,
    @Query('q') String? q,
    @Query('limit') int? limit,
    @Query('offset') int? offset,
  });

  /// Makes the pick lists of a wave: one per warehouse, or per warehouse and zone, with the lines.
  /// of the chosen delivery notes that are not on a list yet.
  @POST('/api/v1/pick-lists')
  Future<List<PickListSummary>> createLists({
    @Body() required CreatePickListsInput body,
  });

  /// The planned delivery notes with lines that still have to be put on a pick list, the earliest.
  /// planned date first (at most 200): what a wave is chosen from.
  ///
  /// [zone] - Only lines in this zone.
  ///
  /// [carrier] - Part of the name of the carrier.
  ///
  /// [plannedFrom] - Planned on or after this day.
  ///
  /// [plannedTo] - Planned on or before this day.
  @GET('/api/v1/pick-lists/candidates')
  Future<List<PickCandidate>> candidates({
    @Query('warehouse_id') String? warehouseId,
    @Query('zone') String? zone,
    @Query('carrier') String? carrier,
    @Query('planned_from') DateTime? plannedFrom,
    @Query('planned_to') DateTime? plannedTo,
  });

  /// One pick list with its lines in walking order.
  @GET('/api/v1/pick-lists/{id}')
  Future<PickList> getList({
    @Path('id') required String id,
  });

  /// Says who picks an open list. It is a message to colleagues: anybody who may pick still can.
  @PUT('/api/v1/pick-lists/{id}/assignee')
  Future<PickList> assignList({
    @Path('id') required String id,
    @Body() required AssignPickListInput body,
  });

  /// Closes an open list before everything is picked. What was picked stays picked; the lines still.
  /// open are released, so that they can go on another list. Closing a closed list does nothing.
  @POST('/api/v1/pick-lists/{id}/close')
  Future<PickList> closeList({
    @Path('id') required String id,
  });

  /// Confirms a pick. The line of the delivery note takes over what was picked: the lot or serial.
  /// number that was scanned and, after a short pick, the smaller quantity (a line of which nothing.
  /// was picked is removed). The last pick completes the list. Sending the same confirmation twice.
  /// is harmless.
  @POST('/api/v1/pick-lists/{id}/lines/{line_id}/confirm')
  Future<PickList> confirmPick({
    @Path('id') required String id,
    @Path('line_id') required String lineId,
    @Body() required ConfirmPickInput body,
  });
}
