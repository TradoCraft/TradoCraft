// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'exchange_rate.dart';

part 'exchange_rate_list.g.dart';

@JsonSerializable()
class ExchangeRateList {
  const ExchangeRateList({
    required this.companyCurrency,
    required this.items,
  });
  
  factory ExchangeRateList.fromJson(Map<String, Object?> json) => _$ExchangeRateListFromJson(json);
  
  /// The company currency, which the rates convert to.
  @JsonKey(name: 'company_currency')
  final String companyCurrency;
  final List<ExchangeRate> items;

  Map<String, Object?> toJson() => _$ExchangeRateListToJson(this);
}
