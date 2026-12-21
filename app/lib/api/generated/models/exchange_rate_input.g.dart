// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'exchange_rate_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ExchangeRateInput _$ExchangeRateInputFromJson(Map<String, dynamic> json) =>
    ExchangeRateInput(
      currency: json['currency'] as String,
      rate: json['rate'] as String,
      rateDate: DateTime.parse(json['rate_date'] as String),
    );

Map<String, dynamic> _$ExchangeRateInputToJson(ExchangeRateInput instance) =>
    <String, dynamic>{
      'currency': instance.currency,
      'rate': instance.rate,
      'rate_date': instance.rateDate.toIso8601String(),
    };
