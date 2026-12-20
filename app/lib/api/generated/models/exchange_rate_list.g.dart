// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'exchange_rate_list.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ExchangeRateList _$ExchangeRateListFromJson(Map<String, dynamic> json) =>
    ExchangeRateList(
      companyCurrency: json['company_currency'] as String,
      items: (json['items'] as List<dynamic>)
          .map((e) => ExchangeRate.fromJson(e as Map<String, dynamic>))
          .toList(),
    );

Map<String, dynamic> _$ExchangeRateListToJson(ExchangeRateList instance) =>
    <String, dynamic>{
      'company_currency': instance.companyCurrency,
      'items': instance.items,
    };
