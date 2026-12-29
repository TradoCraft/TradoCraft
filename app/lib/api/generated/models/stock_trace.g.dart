// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'stock_trace.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

StockTrace _$StockTraceFromJson(Map<String, dynamic> json) => StockTrace(
  customers: (json['customers'] as List<dynamic>)
      .map((e) => StockTraceCustomer.fromJson(e as Map<String, dynamic>))
      .toList(),
  hidden: json['hidden'] as bool,
  issuesWithoutCustomer: (json['issues_without_customer'] as num).toInt(),
  item: StockTraceItem.fromJson(json['item'] as Map<String, dynamic>),
  sources: (json['sources'] as List<dynamic>)
      .map((e) => StockTraceItem.fromJson(e as Map<String, dynamic>))
      .toList(),
  truncated: json['truncated'] as bool,
  uses: (json['uses'] as List<dynamic>)
      .map((e) => StockTraceItem.fromJson(e as Map<String, dynamic>))
      .toList(),
);

Map<String, dynamic> _$StockTraceToJson(StockTrace instance) =>
    <String, dynamic>{
      'customers': instance.customers,
      'hidden': instance.hidden,
      'issues_without_customer': instance.issuesWithoutCustomer,
      'item': instance.item,
      'sources': instance.sources,
      'truncated': instance.truncated,
      'uses': instance.uses,
    };
