// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'quote.g.dart';

/// What a quantity of a supplier product costs on a date.
@JsonSerializable()
class Quote {
  const Quote({
    required this.list,
    required this.net,
    required this.validFrom,
  });
  
  factory Quote.fromJson(Map<String, Object?> json) => _$QuoteFromJson(json);
  
  /// The supplier's list price per unit.
  final String list;

  /// The list price less the supplier's discount; equal to `list` for a non-discountable.
  /// product.
  final String net;

  /// The start date of the price set the price comes from.
  @JsonKey(name: 'valid_from')
  final DateTime validFrom;

  Map<String, Object?> toJson() => _$QuoteToJson(this);
}
