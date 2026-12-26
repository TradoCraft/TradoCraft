// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'analytic_tag.dart';

part 'invoice_line.g.dart';

/// A supplier invoice line.
@JsonSerializable()
class InvoiceLine {
  const InvoiceLine({
    required this.analytics,
    required this.description,
    required this.id,
    required this.invoiceId,
    required this.lineGross,
    required this.lineNet,
    required this.lineNumber,
    required this.lineVat,
    required this.nature,
    required this.quantity,
    required this.reverseChargeRate,
    required this.unitPrice,
    required this.vatRate,
    this.creditedLineId,
    this.productId,
    this.purchaseOrderLineId,
  });
  
  factory InvoiceLine.fromJson(Map<String, Object?> json) => _$InvoiceLineFromJson(json);
  
  /// The cost centre, project and other analytic accounts it is booked on, by dimension.
  final List<AnalyticTag> analytics;

  /// The invoice line a credit note line credits.
  @JsonKey(includeIfNull: false,name: 'credited_line_id')
  final String? creditedLineId;

  /// Description.
  final String description;

  /// Line id.
  final String id;

  /// Invoice id.
  @JsonKey(name: 'invoice_id')
  final String invoiceId;

  /// Net plus VAT.
  @JsonKey(name: 'line_gross')
  final String lineGross;

  /// Quantity times price, 2 decimals.
  @JsonKey(name: 'line_net')
  final String lineNet;

  /// Position on the invoice, from 1.
  @JsonKey(name: 'line_number')
  final int lineNumber;

  /// VAT on the net amount, 2 decimals.
  @JsonKey(name: 'line_vat')
  final String lineVat;

  /// What it is for the VAT return: goods (to sell or use in production) | other_goods |.
  /// services | investment.
  final String nature;

  /// Product, when known.
  @JsonKey(includeIfNull: false,name: 'product_id')
  final String? productId;

  /// The purchase order line this line bills; `None` for a free-text line.
  @JsonKey(includeIfNull: false,name: 'purchase_order_line_id')
  final String? purchaseOrderLineId;

  /// Invoiced quantity.
  final String quantity;

  /// The rate at which the company itself owes the VAT (reverse charge), in percent; 0 when the.
  /// supplier charged it or none is due. It is not part of the line amounts.
  @JsonKey(name: 'reverse_charge_rate')
  final String reverseChargeRate;

  /// Unit price excluding VAT.
  @JsonKey(name: 'unit_price')
  final String unitPrice;

  /// VAT rate in percent.
  @JsonKey(name: 'vat_rate')
  final String vatRate;

  Map<String, Object?> toJson() => _$InvoiceLineToJson(this);
}
