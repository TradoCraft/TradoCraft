// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'exchange_rate.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ExchangeRate _$ExchangeRateFromJson(Map<String, dynamic> json) => ExchangeRate(
  currency: json['currency'] as String,
  id: json['id'] as String,
  rate: json['rate'] as String,
  rateDate: DateTime.parse(json['rate_date'] as String),
  source: json['source'] as String,
  updatedAt: DateTime.parse(json['updated_at'] as String),
);

Map<String, dynamic> _$ExchangeRateToJson(ExchangeRate instance) =>
    <String, dynamic>{
      'currency': instance.currency,
      'id': instance.id,
      'rate': instance.rate,
      'rate_date': instance.rateDate.toIso8601String(),
      'source': instance.source,
      'updated_at': instance.updatedAt.toIso8601String(),
    };
