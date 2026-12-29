// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'stock_trace_link.g.dart';

/// How an item of a trace is connected to one that is a step closer to the start.
@JsonSerializable()
class StockTraceLink {
  const StockTraceLink({
    required this.at,
    required this.itemId,
    required this.quantity,
    this.productionOrderId,
    this.productionOrderNumber,
    this.removedAt,
  });
  
  factory StockTraceLink.fromJson(Map<String, Object?> json) => _$StockTraceLinkFromJson(json);
  
  final DateTime at;

  /// The item a step closer to the start.
  @JsonKey(name: 'item_id')
  final String itemId;

  /// The production order that used the one to make the other. Empty for a unit that was built.
  /// in with its serial number, and when the user may not see production orders.
  @JsonKey(includeIfNull: false,name: 'production_order_id')
  final String? productionOrderId;
  @JsonKey(includeIfNull: false,name: 'production_order_number')
  final String? productionOrderNumber;

  /// How much of the component the production order used in all.
  final String quantity;

  /// The component was taken out again: the trace does not go on from here.
  @JsonKey(includeIfNull: false,name: 'removed_at')
  final DateTime? removedAt;

  Map<String, Object?> toJson() => _$StockTraceLinkToJson(this);
}
