// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'stock_trace_customer.dart';
import 'stock_trace_item.dart';

part 'stock_trace.g.dart';

@JsonSerializable()
class StockTrace {
  const StockTrace({
    required this.customers,
    required this.hidden,
    required this.issuesWithoutCustomer,
    required this.item,
    required this.sources,
    required this.truncated,
    required this.uses,
  });
  
  factory StockTrace.fromJson(Map<String, Object?> json) => _$StockTraceFromJson(json);
  
  /// Who received it, or something it was used in. Units that came back are left out.
  final List<StockTraceCustomer> customers;

  /// Numbers or names are left out that the user may not see.
  final bool hidden;

  /// How often these goods went out, shipped, for a repair or used by hand, without a customer.
  /// being named.
  @JsonKey(name: 'issues_without_customer')
  final int issuesWithoutCustomer;

  /// The lot or unit the trace is of, with everything that came in and went out.
  final StockTraceItem item;

  /// What it was made of, step by step.
  final List<StockTraceItem> sources;

  /// Not everything is shown: there are more items than can be followed.
  final bool truncated;

  /// What it was used in, step by step.
  final List<StockTraceItem> uses;

  Map<String, Object?> toJson() => _$StockTraceToJson(this);
}
