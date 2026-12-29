// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'stock_trace_event.g.dart';

/// How goods came into stock or left it. Moves of one document are added up.
@JsonSerializable()
class StockTraceEvent {
  const StockTraceEvent({
    required this.at,
    required this.note,
    required this.outgoing,
    required this.quantity,
    required this.reason,
    this.customerId,
    this.customerName,
    this.documentId,
    this.documentNumber,
    this.documentType,
    this.supplierId,
    this.supplierName,
  });
  
  factory StockTraceEvent.fromJson(Map<String, Object?> json) => _$StockTraceEventFromJson(json);
  
  /// The first move.
  final DateTime at;
  @JsonKey(includeIfNull: false,name: 'customer_id')
  final String? customerId;
  @JsonKey(includeIfNull: false,name: 'customer_name')
  final String? customerName;
  @JsonKey(includeIfNull: false,name: 'document_id')
  final String? documentId;
  @JsonKey(includeIfNull: false,name: 'document_number')
  final String? documentNumber;

  /// goods_receipt | production_order | delivery_note | sales_order | stock_count | …
  @JsonKey(includeIfNull: false,name: 'document_type')
  final String? documentType;
  final String note;

  /// Out of stock; otherwise into stock.
  final bool outgoing;
  final String quantity;

  /// The reason of the stock move, such as purchase_receipt, shipment or scrap.
  final String reason;
  @JsonKey(includeIfNull: false,name: 'supplier_id')
  final String? supplierId;
  @JsonKey(includeIfNull: false,name: 'supplier_name')
  final String? supplierName;

  Map<String, Object?> toJson() => _$StockTraceEventToJson(this);
}
