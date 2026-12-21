// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'exchange_rate.g.dart';

@JsonSerializable()
class ExchangeRate {
  const ExchangeRate({
    required this.currency,
    required this.id,
    required this.rate,
    required this.rateDate,
    required this.source,
    required this.updatedAt,
  });
  
  factory ExchangeRate.fromJson(Map<String, Object?> json) => _$ExchangeRateFromJson(json);
  
  /// The other currency, such as USD.
  final String currency;
  final String id;

  /// Units of the company currency for one unit of `currency`.
  final String rate;

  /// The rate holds from this date until the next rate of the currency.
  @JsonKey(name: 'rate_date')
  final DateTime rateDate;

  /// manual | import
  final String source;
  @JsonKey(name: 'updated_at')
  final DateTime updatedAt;

  Map<String, Object?> toJson() => _$ExchangeRateToJson(this);
}
