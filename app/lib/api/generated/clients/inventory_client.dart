// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'dart:convert';
import 'dart:typed_data';
import 'package:dio/dio.dart';
import 'package:retrofit/retrofit.dart';

import '../models/adjustment_input.dart';
import '../models/count_accuracy.dart';
import '../models/count_class_input.dart';
import '../models/count_class_page.dart';
import '../models/count_detail.dart';
import '../models/count_entries.dart';
import '../models/count_input.dart';
import '../models/count_page.dart';
import '../models/count_plan.dart';
import '../models/count_plan_input.dart';
import '../models/exchange_rate.dart';
import '../models/exchange_rate_input.dart';
import '../models/exchange_rate_list.dart';
import '../models/financial_report_format.dart';
import '../models/integrity.dart';
import '../models/issue_input.dart';
import '../models/label_request.dart';
import '../models/line_reservation.dart';
import '../models/location.dart';
import '../models/location_input.dart';
import '../models/lot.dart';
import '../models/lot_detail.dart';
import '../models/lot_input.dart';
import '../models/lot_page.dart';
import '../models/lot_status_input.dart';
import '../models/move_page.dart';
import '../models/new_warehouse_transfer.dart';
import '../models/order_availability.dart';
import '../models/product_cost.dart';
import '../models/product_stock_page.dart';
import '../models/product_uom.dart';
import '../models/product_uoms_input.dart';
import '../models/put_away_input.dart';
import '../models/put_away_list.dart';
import '../models/put_away_rule.dart';
import '../models/put_away_rule_input.dart';
import '../models/quarantine_rule.dart';
import '../models/quarantine_rule_input.dart';
import '../models/rebuilt.dart';
import '../models/recall_customer_input.dart';
import '../models/recall_customer_update.dart';
import '../models/recall_detail.dart';
import '../models/recall_input.dart';
import '../models/recall_page.dart';
import '../models/recall_status_input.dart';
import '../models/receipt_input.dart';
import '../models/replenishment_input.dart';
import '../models/replenishment_level.dart';
import '../models/replenishment_level_input.dart';
import '../models/replenishment_list.dart';
import '../models/reservation_row.dart';
import '../models/reserve_input.dart';
import '../models/reverse_input.dart';
import '../models/scan_result.dart';
import '../models/serial_count_detail.dart';
import '../models/serial_count_input.dart';
import '../models/serial_count_page.dart';
import '../models/serial_count_posting.dart';
import '../models/serial_count_unit.dart';
import '../models/serial_scan.dart';
import '../models/stock_move.dart';
import '../models/stock_row_page.dart';
import '../models/stock_trace.dart';
import '../models/stock_valuation.dart';
import '../models/transfer_arrivals.dart';
import '../models/transfer_input.dart';
import '../models/transfer_losses.dart';
import '../models/uom.dart';
import '../models/uom_input.dart';
import '../models/warehouse.dart';
import '../models/warehouse_input.dart';
import '../models/warehouse_transfer_change.dart';
import '../models/warehouse_transfer_detail.dart';
import '../models/warehouse_transfer_page.dart';
import '../models/warehouse_transfer_send.dart';

part 'inventory_client.g.dart';

@RestApi()
abstract class InventoryClient {
  factory InventoryClient(Dio dio, {String? baseUrl}) = _InventoryClient;

  /// Rates of the company, newest first.
  ///
  /// [currency] - Only this currency.
  ///
  /// [from] - Only rates from this date on.
  ///
  /// [to] - Only rates up to this date.
  @GET('/api/v1/exchange-rates')
  Future<ExchangeRateList> listRates({
    @Query('currency') String? currency,
    @Query('from') DateTime? from,
    @Query('to') DateTime? to,
  });

  /// Enters the rate of a currency on a date; a rate already on that date is replaced.
  @POST('/api/v1/exchange-rates')
  Future<ExchangeRate> putRateRoute({
    @Body() required ExchangeRateInput body,
  });

  /// Deletes a rate (audited). Moves that used it keep the rate they booked.
  @DELETE('/api/v1/exchange-rates/{id}')
  Future<void> deleteRate({
    @Path('id') required String id,
  });

  /// Corrects the stock at a location to a counted quantity, or by a difference.
  @POST('/api/v1/inventory/adjustments')
  Future<StockMove> adjust({
    @Body() required AdjustmentInput body,
  });

  /// Recomputes balances, serial locations and the cost projection from the ledger.
  @POST('/api/v1/inventory/balances/rebuild')
  Future<Rebuilt> rebuild();

  /// How accurate the stock was, by what the counts posted in a period found.
  ///
  /// [warehouseId] - One warehouse; without it all of them.
  ///
  /// [from] - First day the counts were posted; twelve months back when left out.
  ///
  /// [to] - Last day; today when left out.
  @GET('/api/v1/inventory/count-accuracy')
  Future<CountAccuracy> countAccuracy({
    @Query('warehouse_id') String? warehouseId,
    @Query('from') DateTime? from,
    @Query('to') DateTime? to,
  });

  /// The plan of a warehouse for its cycle counts, with how far each class is.
  @GET('/api/v1/inventory/count-plans/{warehouse_id}')
  Future<CountPlan> getCountPlan({
    @Path('warehouse_id') required String warehouseId,
  });

  /// Sets the plan of a warehouse and works out the classes of its products.
  @PUT('/api/v1/inventory/count-plans/{warehouse_id}')
  Future<CountPlan> setCountPlan({
    @Path('warehouse_id') required String warehouseId,
    @Body() required CountPlanInput body,
  });

  /// Makes the next planned count now, without waiting for the worker.
  @POST('/api/v1/inventory/count-plans/{warehouse_id}/counts')
  Future<CountDetail> planCountNow({
    @Path('warehouse_id') required String warehouseId,
  });

  /// The products of a warehouse with their class: by class, then those with the highest value first.
  ///
  /// [class] - A | B | C.
  ///
  /// [unknownCost] - Only products with use that has no known cost, and no class set by hand.
  ///
  /// [q] - Part of the product code or name.
  ///
  /// [limit] - Page size (default 50, at most 200).
  @GET('/api/v1/inventory/count-plans/{warehouse_id}/products')
  Future<CountClassPage> listCountClasses({
    @Path('warehouse_id') required String warehouseId,
    @Query('class') String? classValue,
    @Query('unknown_cost') bool? unknownCost,
    @Query('q') String? q,
    @Query('limit') int? limit,
    @Query('offset') int? offset,
  });

  /// Sets the class of a product in a warehouse by hand, or gives it back its computed class.
  @PUT('/api/v1/inventory/count-plans/{warehouse_id}/products/{product_id}')
  Future<void> setCountClass({
    @Path('warehouse_id') required String warehouseId,
    @Path('product_id') required String productId,
    @Body() required CountClassInput body,
  });

  /// [status] - counting | posted | cancelled.
  ///
  /// [q] - Part of the count number or of the warehouse code.
  ///
  /// [limit] - Page size (default 50, at most 200).
  ///
  /// [offset] - Rows to skip, newest first.
  @GET('/api/v1/inventory/counts')
  Future<CountPage> listCounts({
    @Query('status') String? status,
    @Query('warehouse_id') String? warehouseId,
    @Query('q') String? q,
    @Query('limit') int? limit,
    @Query('offset') int? offset,
  });

  /// Starts a count of a warehouse (or a location, or a product in it) and snapshots what the system.
  /// expects. Units with a serial number are counted by scanning them (`/inventory/serial-counts`).
  @POST('/api/v1/inventory/counts')
  Future<CountDetail> createCount({
    @Body() required CountInput body,
  });

  @GET('/api/v1/inventory/counts/{id}')
  Future<CountDetail> getCount({
    @Path('id') required String id,
  });

  @POST('/api/v1/inventory/counts/{id}/cancel')
  Future<CountDetail> cancelCount({
    @Path('id') required String id,
  });

  /// Checks what was counted so far. Lines with a difference above the tolerance of the warehouse.
  /// (`tolerance_percent` or `tolerance_value` of its count plan) lose their quantity and are.
  /// counted a second time; that second quantity stands.
  @POST('/api/v1/inventory/counts/{id}/check')
  Future<CountDetail> checkCount({
    @Path('id') required String id,
  });

  /// Enters counted quantities, and adds lines for stock that was not expected.
  @PUT('/api/v1/inventory/counts/{id}/lines')
  Future<CountDetail> enterCounts({
    @Path('id') required String id,
    @Body() required CountEntries body,
  });

  /// Posts the count: one adjustment move for every counted line that differs from the stock when.
  /// it was counted. Lines without a counted quantity are left alone. Refused while lines have to be.
  /// counted a second time.
  @POST('/api/v1/inventory/counts/{id}/post')
  Future<CountDetail> postCount({
    @Path('id') required String id,
  });

  /// Compares the balances and the cost projection with the ledger.
  @GET('/api/v1/inventory/integrity')
  Future<Integrity> integrity();

  /// Takes stock out of a location. The reason decides where it goes: a customer (`shipment`),.
  /// production consumption (`consumption`, `repair_use`) or scrap.
  @POST('/api/v1/inventory/issues')
  Future<StockMove> issue({
    @Body() required IssueInput body,
  });

  /// Labels as a PDF, in the order of the items, each as many times as asked.
  @POST('/api/v1/inventory/labels')
  Future<void> labelsPdf({
    @Body() required LabelRequest body,
  });

  @POST('/api/v1/inventory/locations')
  Future<Location> createLocation({
    @Body() required LocationInput body,
  });

  @PUT('/api/v1/inventory/locations/{id}')
  Future<Location> updateLocation({
    @Path('id') required String id,
    @Body() required LocationInput body,
  });

  /// At most 500 lots, what expires first on top.
  ///
  /// [inStock] - Only lots with stock.
  @GET('/api/v1/inventory/lots')
  Future<List<Lot>> listLots({
    @Query('product_id') String? productId,
    @Query('in_stock') bool? inStock,
  });

  /// Lots page by page, the newest first.
  ///
  /// [inStock] - Only lots with stock.
  ///
  /// [status] - available | quarantine | blocked.
  ///
  /// [q] - Part of the lot number, or of the product code or name.
  ///
  /// [limit] - Page size (default 50, at most 200).
  @GET('/api/v1/inventory/lots/page')
  Future<LotPage> pageLots({
    @Query('product_id') String? productId,
    @Query('in_stock') bool? inStock,
    @Query('status') String? status,
    @Query('q') String? q,
    @Query('limit') int? limit,
    @Query('offset') int? offset,
  });

  /// A lot, and what was decided about it.
  @GET('/api/v1/inventory/lots/{id}')
  Future<LotDetail> getLot({
    @Path('id') required String id,
  });

  @PUT('/api/v1/inventory/lots/{id}')
  Future<Lot> updateLot({
    @Path('id') required String id,
    @Body() required LotInput body,
  });

  /// Puts a lot in quarantine, blocks it or releases it. Whoever handles stock can stop a lot;.
  /// making it freer (blocked to quarantine, or available) takes `inventory.admin`.
  @PUT('/api/v1/inventory/lots/{id}/status')
  Future<LotDetail> setLotStatus({
    @Path('id') required String id,
    @Body() required LotStatusInput body,
  });

  /// Where a lot came from, what it was used in and who received it.
  @GET('/api/v1/inventory/lots/{id}/trace')
  Future<StockTrace> traceLot({
    @Path('id') required String id,
  });

  /// [locationId] - Moves from or to this location.
  ///
  /// [kind] - receipt | issue | transfer | adjustment.
  @GET('/api/v1/inventory/moves')
  Future<MovePage> listMoves({
    @Query('product_id') String? productId,
    @Query('location_id') String? locationId,
    @Query('lot_id') String? lotId,
    @Query('serial_unit_id') String? serialUnitId,
    @Query('kind') String? kind,
    @Query('reference_type') String? referenceType,
    @Query('reference_id') String? referenceId,
    @Query('limit') int? limit,
    @Query('offset') int? offset,
  });

  @GET('/api/v1/inventory/moves/{id}')
  Future<StockMove> getMove({
    @Path('id') required String id,
  });

  /// Undoes a move with a new move in the opposite direction. The original stays in the ledger.
  @POST('/api/v1/inventory/moves/{id}/reverse')
  Future<StockMove> reverse({
    @Path('id') required String id,
    @Body() required ReverseInput body,
  });

  @GET('/api/v1/inventory/order-lines/{id}/reservation')
  Future<LineReservation> getReservation({
    @Path('id') required String id,
  });

  /// Sets how much stock is reserved for an order line. Idempotent: the same call twice changes.
  /// nothing the second time.
  @PUT('/api/v1/inventory/order-lines/{id}/reservation')
  Future<LineReservation> setReservation({
    @Path('id') required String id,
    @Body() required ReserveInput body,
  });

  /// Availability (ATP) of every line of the order: what is in the warehouses, what is reserved,.
  /// and what this order's lines still lack. Van stock is not counted.
  @GET('/api/v1/inventory/orders/{id}/availability')
  Future<OrderAvailability> orderAvailability({
    @Path('id') required String id,
  });

  /// The average cost and stock value of a product now, with what changed them: goods that came in,.
  /// reversals, invoice prices and landed costs.
  ///
  /// [limit] - Default 50, at most 200.
  @GET('/api/v1/inventory/products/{id}/cost')
  Future<ProductCost> productCost({
    @Path('id') required String id,
    @Query('limit') int? limit,
    @Query('offset') int? offset,
  });

  @GET('/api/v1/inventory/products/{id}/uoms')
  Future<List<ProductUom>> productUoms({
    @Path('id') required String id,
  });

  /// Replaces the product-specific units (for example a box of 12 pieces).
  @PUT('/api/v1/inventory/products/{id}/uoms')
  Future<List<ProductUom>> setProductUoms({
    @Path('id') required String id,
    @Body() required ProductUomsInput body,
  });

  /// What stands in the receiving locations of a warehouse, and where it goes.
  @GET('/api/v1/inventory/put-away')
  Future<PutAwayList> putAwayList({
    @Query('warehouse_id') required String warehouseId,
  });

  /// Puts goods from receiving in their place.
  @POST('/api/v1/inventory/put-away')
  Future<StockMove> putAway({
    @Body() required PutAwayInput body,
  });

  /// The rules of a warehouse, in the order they are tried.
  @GET('/api/v1/inventory/put-away/rules')
  Future<List<PutAwayRule>> listPutAwayRules({
    @Query('warehouse_id') required String warehouseId,
  });

  @POST('/api/v1/inventory/put-away/rules')
  Future<PutAwayRule> createPutAwayRule({
    @Body() required PutAwayRuleInput body,
  });

  @PUT('/api/v1/inventory/put-away/rules/{id}')
  Future<PutAwayRule> updatePutAwayRule({
    @Path('id') required String id,
    @Body() required PutAwayRuleInput body,
  });

  @DELETE('/api/v1/inventory/put-away/rules/{id}')
  Future<void> deletePutAwayRule({
    @Path('id') required String id,
  });

  /// Which new lots start in quarantine: of these products, or from these suppliers.
  @GET('/api/v1/inventory/quarantine-rules')
  Future<List<QuarantineRule>> listQuarantineRules();

  /// Adds a rule for a product or a supplier. Lots that are there already stay as they are.
  @POST('/api/v1/inventory/quarantine-rules')
  Future<QuarantineRule> createQuarantineRule({
    @Body() required QuarantineRuleInput body,
  });

  @DELETE('/api/v1/inventory/quarantine-rules/{id}')
  Future<void> deleteQuarantineRule({
    @Path('id') required String id,
  });

  /// Recalls, the newest first.
  ///
  /// [status] - open | closed.
  ///
  /// [q] - Part of the recall, lot or serial number, or of the product code or name.
  ///
  /// [limit] - Page size (default 50, at most 200).
  @GET('/api/v1/inventory/recalls')
  Future<RecallPage> listRecalls({
    @Query('status') String? status,
    @Query('q') String? q,
    @Query('limit') int? limit,
    @Query('offset') int? offset,
  });

  /// Starts a recall of a lot or serial unit with the customers its trace finds. The lot itself is.
  /// not blocked by this.
  @POST('/api/v1/inventory/recalls')
  Future<RecallDetail> createRecall({
    @Body() required RecallInput body,
  });

  @GET('/api/v1/inventory/recalls/{id}')
  Future<RecallDetail> getRecall({
    @Path('id') required String id,
  });

  /// Adds a customer the trace could not find.
  @POST('/api/v1/inventory/recalls/{id}/customers')
  Future<RecallDetail> addRecallCustomer({
    @Path('id') required String id,
    @Body() required RecallCustomerInput body,
  });

  /// Notes what was agreed with a customer, and whether that settles it.
  @PUT('/api/v1/inventory/recalls/{id}/customers/{customer_id}')
  Future<RecallDetail> updateRecallCustomer({
    @Path('id') required String id,
    @Path('customer_id') required String customerId,
    @Body() required RecallCustomerUpdate body,
  });

  /// Follows the goods again and adds the customers who received some since.
  @POST('/api/v1/inventory/recalls/{id}/refresh')
  Future<RecallDetail> refreshRecall({
    @Path('id') required String id,
  });

  /// Closes a recall, once every customer on it was dealt with, or opens it again.
  @PUT('/api/v1/inventory/recalls/{id}/status')
  Future<RecallDetail> setRecallStatus({
    @Path('id') required String id,
    @Body() required RecallStatusInput body,
  });

  /// Receives stock at a location from outside (a manual receipt; purchasing posts its own).
  @POST('/api/v1/inventory/receipts')
  Future<StockMove> receive({
    @Body() required ReceiptInput body,
  });

  /// The picking locations of a warehouse that are below their minimum, and what fills them.
  @GET('/api/v1/inventory/replenishment')
  Future<ReplenishmentList> replenishmentList({
    @Query('warehouse_id') required String warehouseId,
  });

  /// Brings goods from storage to a picking location.
  @POST('/api/v1/inventory/replenishment')
  Future<StockMove> replenish({
    @Body() required ReplenishmentInput body,
  });

  /// The levels of the picking locations of a warehouse, in walking order.
  @GET('/api/v1/inventory/replenishment/levels')
  Future<List<ReplenishmentLevel>> listReplenishmentLevels({
    @Query('warehouse_id') required String warehouseId,
  });

  @POST('/api/v1/inventory/replenishment/levels')
  Future<ReplenishmentLevel> createReplenishmentLevel({
    @Body() required ReplenishmentLevelInput body,
  });

  @PUT('/api/v1/inventory/replenishment/levels/{id}')
  Future<ReplenishmentLevel> updateReplenishmentLevel({
    @Path('id') required String id,
    @Body() required ReplenishmentLevelInput body,
  });

  @DELETE('/api/v1/inventory/replenishment/levels/{id}')
  Future<void> deleteReplenishmentLevel({
    @Path('id') required String id,
  });

  /// Active reservations, for example to see which orders hold a product. Paged with `limit` and.
  /// `offset`; a page shorter than `limit` is the last one.
  ///
  /// [limit] - Page size (default 100, at most 500).
  ///
  /// [offset] - Rows to skip, in the order of the list.
  @GET('/api/v1/inventory/reservations')
  Future<List<ReservationRow>> listReservations({
    @Query('product_id') String? productId,
    @Query('order_id') String? orderId,
    @Query('limit') int? limit,
    @Query('offset') int? offset,
  });

  /// Resolves a scanned code.
  ///
  /// [code] - The code as the scanner sent it; a GS1 code with its group separators (ASCII 29) or in.
  /// the form with parentheses.
  @GET('/api/v1/inventory/scan')
  Future<ScanResult> scan({
    @Query('code') required String code,
  });

  /// [status] - counting | posted | cancelled.
  ///
  /// [q] - Part of the count number, or of the warehouse or location code.
  ///
  /// [limit] - Page size (default 50, at most 200).
  ///
  /// [offset] - Rows to skip, newest first.
  @GET('/api/v1/inventory/serial-counts')
  Future<SerialCountPage> listSerialCounts({
    @Query('status') String? status,
    @Query('q') String? q,
    @Query('limit') int? limit,
    @Query('offset') int? offset,
  });

  /// Starts a count of the units at a location, and keeps which ones the system has there.
  @POST('/api/v1/inventory/serial-counts')
  Future<SerialCountDetail> createSerialCount({
    @Body() required SerialCountInput body,
  });

  @GET('/api/v1/inventory/serial-counts/{id}')
  Future<SerialCountDetail> getSerialCount({
    @Path('id') required String id,
  });

  /// Closes the count without changing any stock.
  @POST('/api/v1/inventory/serial-counts/{id}/cancel')
  Future<SerialCountDetail> cancelSerialCount({
    @Path('id') required String id,
  });

  /// Posts the count: missing units are written off, moved to where they are, or left; units that.
  /// were found are booked at the location. The request names every one of them; when that is not.
  /// what the count shows now, it is refused.
  @POST('/api/v1/inventory/serial-counts/{id}/post')
  Future<SerialCountDetail> postSerialCount({
    @Path('id') required String id,
    @Body() required SerialCountPosting body,
  });

  /// Records that a unit was scanned at the location. Scanning it again is harmless, and says that.
  /// it is there now.
  @POST('/api/v1/inventory/serial-counts/{id}/units')
  Future<SerialCountUnit> scanSerialUnit({
    @Path('id') required String id,
    @Body() required SerialScan body,
  });

  /// Takes back a scan that was a mistake.
  @DELETE('/api/v1/inventory/serial-counts/{id}/units/{unit_id}')
  Future<SerialCountDetail> unscanSerialUnit({
    @Path('id') required String id,
    @Path('unit_id') required String unitId,
  });

  /// Where a serial unit came from, what it was built into and who received it.
  @GET('/api/v1/inventory/serial-units/{id}/trace')
  Future<StockTrace> traceSerialUnit({
    @Path('id') required String id,
  });

  /// [q] - Searches product code, name, barcode and lot number.
  ///
  /// [includeZero] - Include rows with zero stock (default false).
  @GET('/api/v1/inventory/stock')
  Future<StockRowPage> listStock({
    @Query('product_id') String? productId,
    @Query('warehouse_id') String? warehouseId,
    @Query('location_id') String? locationId,
    @Query('lot_id') String? lotId,
    @Query('q') String? q,
    @Query('include_zero') bool? includeZero,
    @Query('limit') int? limit,
    @Query('offset') int? offset,
  });

  /// [warehouseId] - Count only this warehouse (a van too).
  ///
  /// [q] - Searches code, name and barcode.
  ///
  /// [inStock] - Only products that have stock.
  ///
  /// [belowReorder] - Only products below their reorder minimum.
  @GET('/api/v1/inventory/stock/products')
  Future<ProductStockPage> listProductStock({
    @Query('product_id') String? productId,
    @Query('warehouse_id') String? warehouseId,
    @Query('q') String? q,
    @Query('in_stock') bool? inStock,
    @Query('below_reorder') bool? belowReorder,
    @Query('limit') int? limit,
    @Query('offset') int? offset,
  });

  /// Moves stock between two locations (also from a warehouse to a service van).
  @POST('/api/v1/inventory/transfers')
  Future<StockMove> transfer({
    @Body() required TransferInput body,
  });

  @GET('/api/v1/inventory/uoms')
  Future<List<Uom>> listUoms();

  @POST('/api/v1/inventory/uoms')
  Future<Uom> createUom({
    @Body() required UomInput body,
  });

  /// The value of the stock at internal locations from the ledger: per product the quantity, the.
  /// value (moves and cost adjustments) and the average cost, at a date or now.
  ///
  /// [date] - The value at the end of this day (UTC); default: now.
  @GET('/api/v1/inventory/valuation')
  Future<StockValuation> valuation({
    @Query('date') DateTime? date,
  });

  /// The value of the stock per product and in total, at a date or now, as PDF, CSV or Excel file.
  ///
  /// [date] - The value at the end of this day (UTC); default: now.
  ///
  /// [language] - The language of the headings; default: that of the company.
  @GET('/api/v1/inventory/valuation/file')
  @DioResponseType(ResponseType.stream)
  Stream<String> valuationFile({
    @Query('format') required FinancialReportFormat format,
    @Query('date') DateTime? date,
    @Query('language') String? language,
  });

  /// The transfers, newest first: with `status=in_transit` what is on its way.
  ///
  /// [status] - draft | in_transit | done | cancelled.
  ///
  /// [warehouseId] - From or to this warehouse.
  ///
  /// [q] - Part of the number or of the note.
  ///
  /// [limit] - Page size (default 50, at most 200).
  @GET('/api/v1/inventory/warehouse-transfers')
  Future<WarehouseTransferPage> listWarehouseTransfers({
    @Query('status') String? status,
    @Query('warehouse_id') String? warehouseId,
    @Query('q') String? q,
    @Query('limit') int? limit,
    @Query('offset') int? offset,
  });

  /// Prepares a transfer to another warehouse. Nothing moves until it is sent.
  @POST('/api/v1/inventory/warehouse-transfers')
  Future<WarehouseTransferDetail> createWarehouseTransfer({
    @Body() required NewWarehouseTransfer body,
  });

  @GET('/api/v1/inventory/warehouse-transfers/{id}')
  Future<WarehouseTransferDetail> getWarehouseTransfer({
    @Path('id') required String id,
  });

  /// Changes a draft: the lines given replace the ones it had.
  @PUT('/api/v1/inventory/warehouse-transfers/{id}')
  Future<WarehouseTransferDetail> updateWarehouseTransfer({
    @Path('id') required String id,
    @Body() required WarehouseTransferChange body,
  });

  /// Cancels a draft. Goods that were sent come back with a return.
  @POST('/api/v1/inventory/warehouse-transfers/{id}/cancel')
  Future<WarehouseTransferDetail> cancelWarehouseTransfer({
    @Path('id') required String id,
  });

  /// Receives goods that were on their way, all or a part; the rest stays in transit.
  @POST('/api/v1/inventory/warehouse-transfers/{id}/receive')
  Future<WarehouseTransferDetail> receiveWarehouseTransfer({
    @Path('id') required String id,
    @Body() required TransferArrivals body,
  });

  /// Puts goods that were on their way back in the warehouse they came from.
  @POST('/api/v1/inventory/warehouse-transfers/{id}/return')
  Future<WarehouseTransferDetail> returnWarehouseTransfer({
    @Path('id') required String id,
    @Body() required TransferArrivals body,
  });

  /// Sends a draft: all its goods leave their locations, or none do. Sending again what was sent.
  /// changes nothing.
  @POST('/api/v1/inventory/warehouse-transfers/{id}/send')
  Future<WarehouseTransferDetail> sendWarehouseTransfer({
    @Path('id') required String id,
    @Body() required WarehouseTransferSend body,
  });

  /// Writes off goods that never arrived, as a stock correction with its cost.
  @POST('/api/v1/inventory/warehouse-transfers/{id}/write-off')
  Future<WarehouseTransferDetail> writeOffWarehouseTransfer({
    @Path('id') required String id,
    @Body() required TransferLosses body,
  });

  @GET('/api/v1/inventory/warehouses')
  Future<List<Warehouse>> listWarehouses();

  /// Creates a warehouse or service van with one default location (`MAIN`, for a van `VAN`).
  @POST('/api/v1/inventory/warehouses')
  Future<Warehouse> createWarehouse({
    @Body() required WarehouseInput body,
  });

  @PUT('/api/v1/inventory/warehouses/{id}')
  Future<Warehouse> updateWarehouse({
    @Path('id') required String id,
    @Body() required WarehouseInput body,
  });
}
