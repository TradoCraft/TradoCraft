// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'invoice_line_input.g.dart';

/// A line of an invoice being created or replaced.
@JsonSerializable()
class InvoiceLineInput {
  const InvoiceLineInput({
    required this.quantity,
    required this.unitPrice,
    this.analytics,
    this.description,
    this.nature,
    this.productId,
    this.purchaseOrderLineId,
    this.reverseChargeRate,
    this.vatRate,
  });
  
  factory InvoiceLineInput.fromJson(Map<String, Object?> json) => _$InvoiceLineInputFromJson(json);
  
  /// Analytic accounts, at most one per dimension; omitted or null takes those of the purchase.
  /// order. When a change gives them for no line at all, the lines it leaves in place keep theirs.
  @JsonKey(includeIfNull: false)
  final List<String>? analytics;

  /// Description; required for a free-text line, defaults to the product name otherwise.
  @JsonKey(includeIfNull: false)
  final String? description;

  /// goods (to sell or use in production) | other_goods | services | investment. Default: goods.
  /// for a product that is no service, else services.
  @JsonKey(includeIfNull: false)
  final String? nature;

  /// Product for a free-text line; taken from the order line otherwise.
  @JsonKey(includeIfNull: false,name: 'product_id')
  final String? productId;

  /// The purchase order line billed; requires the invoice to have a purchase order.
  @JsonKey(includeIfNull: false,name: 'purchase_order_line_id')
  final String? purchaseOrderLineId;

  /// Invoiced quantity (greater than zero, at most 4 decimals).
  final String quantity;

  /// The rate of the reverse charge, for a regime without VAT. Default: that of the order line,.
  /// else the company's standard rate; 0 for goods from outside the EU, whose VAT customs.
  /// charges.
  @JsonKey(includeIfNull: false,name: 'reverse_charge_rate')
  final String? reverseChargeRate;

  /// Unit price excluding VAT (at most 4 decimals).
  @JsonKey(name: 'unit_price')
  final String unitPrice;

  /// VAT rate in percent (defaults to linked PO line rate, else company standard rate for.
  /// domestic suppliers and 0 for foreign suppliers).
  @JsonKey(includeIfNull: false,name: 'vat_rate')
  final String? vatRate;

  Map<String, Object?> toJson() => _$InvoiceLineInputToJson(this);
}
