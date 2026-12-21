// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'exchange_rate_input.g.dart';

@JsonSerializable()
class ExchangeRateInput {
  const ExchangeRateInput({
    required this.currency,
    required this.rate,
    required this.rateDate,
  });
  
  factory ExchangeRateInput.fromJson(Map<String, Object?> json) => _$ExchangeRateInputFromJson(json);
  
  final String currency;
  final String rate;
  @JsonKey(name: 'rate_date')
  final DateTime rateDate;

  Map<String, Object?> toJson() => _$ExchangeRateInputToJson(this);
}
