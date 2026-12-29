// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'stock_trace_event.dart';
import 'stock_trace_link.dart';

part 'stock_trace_item.g.dart';

/// A lot, a unit, or what a production order made of a product without lots or serial numbers.
@JsonSerializable()
class StockTraceItem {
  const StockTraceItem({
    required this.events,
    required this.id,
    required this.kind,
    required this.level,
    required this.links,
    required this.number,
    required this.productCode,
    required this.productId,
    required this.productName,
    required this.status,
    required this.unit,
    this.customerId,
    this.customerName,
    this.onHand,
  });
  
  factory StockTraceItem.fromJson(Map<String, Object?> json) => _$StockTraceItemFromJson(json);
  
  /// The customer who has the unit.
  @JsonKey(includeIfNull: false,name: 'customer_id')
  final String? customerId;
  @JsonKey(includeIfNull: false,name: 'customer_name')
  final String? customerName;
  final List<StockTraceEvent> events;

  /// The lot or serial unit; for `untracked` the production order.
  final String id;

  /// lot | serial | untracked (cannot be followed any further)
  final String kind;

  /// Steps from the start of the trace.
  final int level;
  final List<StockTraceLink> links;

  /// The lot or serial number.
  final String number;

  /// Still in our warehouses, or on its way between them. Empty for `untracked`.
  @JsonKey(includeIfNull: false,name: 'on_hand')
  final String? onHand;
  @JsonKey(name: 'product_code')
  final String productCode;
  @JsonKey(name: 'product_id')
  final String productId;
  @JsonKey(name: 'product_name')
  final String productName;

  /// The quality of a lot (available | quarantine | blocked), or the status of a unit.
  final String status;
  final String unit;

  Map<String, Object?> toJson() => _$StockTraceItemToJson(this);
}
