// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'stock_valuation.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

StockValuation _$StockValuationFromJson(Map<String, dynamic> json) =>
    StockValuation(
      currency: json['currency'] as String,
      lines: (json['lines'] as List<dynamic>)
          .map((e) => ValuationLine.fromJson(e as Map<String, dynamic>))
          .toList(),
      totalValue: json['total_value'] as String,
      date: json['date'] == null
          ? null
          : DateTime.parse(json['date'] as String),
    );

Map<String, dynamic> _$StockValuationToJson(StockValuation instance) =>
    <String, dynamic>{
      'currency': instance.currency,
      'date': ?instance.date?.toIso8601String(),
      'lines': instance.lines,
      'total_value': instance.totalValue,
    };
