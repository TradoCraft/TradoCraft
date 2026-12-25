// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:dio/dio.dart';
import 'package:retrofit/retrofit.dart';

import '../models/applied_proposal.dart';
import '../models/apply_proposal_input.dart';
import '../models/goods_receipt_detail.dart';
import '../models/goods_receipt_summary.dart';
import '../models/new_purchase_order_input.dart';
import '../models/new_supplier_closure_input.dart';
import '../models/new_supplier_input.dart';
import '../models/order_budget_check.dart';
import '../models/order_budget_report.dart';
import '../models/price_set.dart';
import '../models/price_set_input.dart';
import '../models/purchase_order_detail.dart';
import '../models/purchase_order_summary.dart';
import '../models/quote.dart';
import '../models/receive_goods_input.dart';
import '../models/set_supplier_product_input.dart';
import '../models/supplier.dart';
import '../models/supplier_closure.dart';
import '../models/supplier_product.dart';
import '../models/update_purchase_order_input.dart';
import '../models/update_supplier_input.dart';
import '../models/vat_check.dart';
import '../models/zone_markups.dart';
import '../models/zone_markups_input.dart';
import '../models/zone_price_proposal.dart';

part 'purchasing_client.g.dart';

@RestApi()
abstract class PurchasingClient {
  factory PurchasingClient(Dio dio, {String? baseUrl}) = _PurchasingClient;

  /// [id] - Goods Receipt ID
  @GET('/api/v1/goods-receipts/{id}')
  Future<GoodsReceiptDetail> getReceipt({
    @Path('id') required String id,
  });

  /// The percentages a price zone adds to supplier prices: one for every supplier and others for.
  /// single suppliers.
  ///
  /// [id] - Price zone ID.
  @GET('/api/v1/price-zones/{id}/supplier-markups')
  Future<ZoneMarkups> getZoneMarkups({
    @Path('id') required String id,
  });

  /// Replaces the markups of a price zone. No price changes until a proposal is applied.
  ///
  /// [id] - Price zone ID.
  @PUT('/api/v1/price-zones/{id}/supplier-markups')
  Future<ZoneMarkups> putZoneMarkups({
    @Path('id') required String id,
    @Body() required ZoneMarkupsInput body,
  });

  /// The zone prices the markups give: per product the net price of its preferred supplier at the.
  /// minimum order quantity plus the markup, rounded with the zone's rounding. Nothing is stored.
  ///
  /// [id] - Price zone ID.
  ///
  /// [validFrom] - The date the prices would start, YYYY-MM-DD. Default: today; not before today.
  @GET('/api/v1/price-zones/{id}/supplier-price-proposal')
  Future<ZonePriceProposal> getZonePriceProposal({
    @Path('id') required String id,
    @Query('valid_from') String? validFrom,
  });

  /// Stores the proposed prices as dated zone prices. Prices in effect are never edited: a price.
  /// that already started on the start date stays, one planned for it is corrected.
  ///
  /// [id] - Price zone ID.
  @POST('/api/v1/price-zones/{id}/supplier-price-proposal')
  Future<AppliedProposal> applyZonePriceProposal({
    @Path('id') required String id,
    @Body() required ApplyProposalInput body,
  });

  /// [id] - Product ID
  @GET('/api/v1/products/{id}/suppliers')
  Future<List<SupplierProduct>> listProductSuppliers({
    @Path('id') required String id,
  });

  @GET('/api/v1/purchase-orders')
  Future<List<PurchaseOrderSummary>> listOrders({
    @Query('supplier_id') String? supplierId,
    @Query('status') String? status,
  });

  @POST('/api/v1/purchase-orders')
  Future<PurchaseOrderDetail> createOrder({
    @Body() required NewPurchaseOrderInput body,
  });

  /// Expense budget, expenses and purchase orders of a fiscal year per value of a dimension.
  ///
  /// [dimensionId] - A row per value of this dimension.
  ///
  /// [fiscalYearId] - Default: that of the budget, else the fiscal year that holds today.
  ///
  /// [budgetId] - Default: the budget of the fiscal year that was approved last.
  @GET('/api/v1/purchase-orders/budget-report')
  Future<OrderBudgetReport> orderBudgetReport({
    @Query('dimension_id') required String dimensionId,
    @Query('fiscal_year_id') String? fiscalYearId,
    @Query('budget_id') String? budgetId,
  });

  /// [id] - Purchase Order ID
  @GET('/api/v1/purchase-orders/{id}')
  Future<PurchaseOrderDetail> getOrder({
    @Path('id') required String id,
  });

  /// [id] - Purchase Order ID
  @PUT('/api/v1/purchase-orders/{id}')
  Future<PurchaseOrderDetail> updateOrder({
    @Path('id') required String id,
    @Body() required UpdatePurchaseOrderInput body,
  });

  /// [id] - Purchase Order ID
  @POST('/api/v1/purchase-orders/{id}/approve')
  Future<PurchaseOrderDetail> approveOrder({
    @Path('id') required String id,
  });

  /// Whether a purchase order goes over what is left of the budgets of its cost centre, project or.
  /// other analytic accounts. It is advice: an order over budget can be approved.
  @GET('/api/v1/purchase-orders/{id}/budget-check')
  Future<OrderBudgetCheck> orderBudgetCheck({
    @Path('id') required String id,
  });

  /// [id] - Purchase Order ID
  @POST('/api/v1/purchase-orders/{id}/cancel')
  Future<PurchaseOrderDetail> cancelOrder({
    @Path('id') required String id,
  });

  /// [id] - Purchase Order ID
  @GET('/api/v1/purchase-orders/{id}/receipts')
  Future<List<GoodsReceiptSummary>> listOrderReceipts({
    @Path('id') required String id,
  });

  /// [id] - Purchase Order ID
  @POST('/api/v1/purchase-orders/{id}/receipts')
  Future<GoodsReceiptDetail> receiveGoods({
    @Path('id') required String id,
    @Body() required ReceiveGoodsInput body,
  });

  /// [id] - Purchase Order ID
  @POST('/api/v1/purchase-orders/{id}/send')
  Future<PurchaseOrderDetail> sendOrder({
    @Path('id') required String id,
  });

  /// [q] - Searches name, code, e-mail address and contact person, ignoring case and accents.
  ///
  /// [limit] - At most this many suppliers (1 to 500); all of them when omitted.
  @GET('/api/v1/suppliers')
  Future<List<Supplier>> listSuppliers({
    @Query('active_only') bool? activeOnly,
    @Query('q') String? q,
    @Query('limit') int? limit,
  });

  @POST('/api/v1/suppliers')
  Future<Supplier> createSupplier({
    @Body() required NewSupplierInput body,
  });

  /// Checks a supplier's VAT number for the supplier form: the format and check digits, other.
  /// suppliers of the company with the same number, and with `lookup=true` the name and address VIES.
  /// has for it (ADR 0058). Advice only; nothing is stored. The lookup needs `purchasing.write`.
  ///
  /// [vatNumber] - The number as typed, with or without prefix, spaces and dots.
  ///
  /// [countryCode] - The country of the customer or supplier (ISO 3166-1 alpha-2): the prefix of a number typed.
  /// without one.
  ///
  /// [excludeId] - A record to leave out of the duplicates: the one being edited.
  ///
  /// [lookup] - Also ask VIES, for the name and address (needs the write permission of the module).
  @GET('/api/v1/suppliers/vat-check')
  Future<VatCheck> checkSupplierVat({
    @Query('vat_number') required String vatNumber,
    @Query('country_code') String? countryCode,
    @Query('exclude_id') String? excludeId,
    @Query('lookup') bool? lookup,
  });

  /// [id] - Supplier ID
  @GET('/api/v1/suppliers/{id}')
  Future<Supplier> getSupplier({
    @Path('id') required String id,
  });

  /// [id] - Supplier ID
  @PUT('/api/v1/suppliers/{id}')
  Future<Supplier> updateSupplier({
    @Path('id') required String id,
    @Body() required UpdateSupplierInput body,
  });

  /// [id] - Supplier ID
  @GET('/api/v1/suppliers/{id}/closures')
  Future<List<SupplierClosure>> listSupplierClosures({
    @Path('id') required String id,
  });

  /// [id] - Supplier ID
  @POST('/api/v1/suppliers/{id}/closures')
  Future<SupplierClosure> addSupplierClosure({
    @Path('id') required String id,
    @Body() required NewSupplierClosureInput body,
  });

  /// [id] - Supplier ID.
  ///
  /// [closureId] - Closure ID.
  @DELETE('/api/v1/suppliers/{id}/closures/{closure_id}')
  Future<void> deleteSupplierClosure({
    @Path('id') required String id,
    @Path('closure_id') required String closureId,
  });

  /// [id] - Supplier ID
  @GET('/api/v1/suppliers/{id}/products')
  Future<List<SupplierProduct>> listSupplierProducts({
    @Path('id') required String id,
  });

  /// [id] - Supplier ID.
  ///
  /// [productId] - Product ID.
  @POST('/api/v1/suppliers/{id}/products/{product_id}')
  Future<SupplierProduct> setSupplierProduct({
    @Path('id') required String id,
    @Path('product_id') required String productId,
    @Body() required SetSupplierProductInput body,
  });

  /// [id] - Supplier ID.
  ///
  /// [productId] - Product ID.
  @DELETE('/api/v1/suppliers/{id}/products/{product_id}')
  Future<void> deleteSupplierProduct({
    @Path('id') required String id,
    @Path('product_id') required String productId,
  });

  /// What a quantity costs on a date: the list price of the price set in effect and the price.
  /// after the supplier's discount. 404 when no list price applies (none has started, the quantity.
  /// is below every break, or the product is priced on request).
  ///
  /// [id] - Supplier ID.
  ///
  /// [productId] - Product ID.
  ///
  /// [quantity] - Default: the minimum order quantity.
  ///
  /// [date] - YYYY-MM-DD. Default: today.
  @GET('/api/v1/suppliers/{id}/products/{product_id}/price')
  Future<Quote> quoteSupplierPrice({
    @Path('id') required String id,
    @Path('product_id') required String productId,
    @Query('quantity') String? quantity,
    @Query('date') String? date,
  });

  /// [id] - Supplier ID.
  ///
  /// [productId] - Product ID.
  @GET('/api/v1/suppliers/{id}/products/{product_id}/prices')
  Future<List<PriceSet>> listSupplierPrices({
    @Path('id') required String id,
    @Path('product_id') required String productId,
  });

  /// Stores the prices that start on one date: a new price set, or a replacement of one that has.
  /// not started. Prices that are or were in effect are history (409).
  ///
  /// [id] - Supplier ID.
  ///
  /// [productId] - Product ID.
  @PUT('/api/v1/suppliers/{id}/products/{product_id}/prices')
  Future<List<PriceSet>> putSupplierPrices({
    @Path('id') required String id,
    @Path('product_id') required String productId,
    @Body() required PriceSetInput body,
  });

  /// Deletes the prices that start on a date, as long as that date has not come (409 otherwise).
  ///
  /// [id] - Supplier ID.
  ///
  /// [productId] - Product ID.
  ///
  /// [validFrom] - Start date of the price set, YYYY-MM-DD.
  @DELETE('/api/v1/suppliers/{id}/products/{product_id}/prices/{valid_from}')
  Future<void> deleteSupplierPrices({
    @Path('id') required String id,
    @Path('product_id') required String productId,
    @Path('valid_from') required String validFrom,
  });
}
