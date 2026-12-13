// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'price_break.dart';

part 'price_set.g.dart';

/// The prices of a supplier product that start on one date.
@JsonSerializable()
class PriceSet {
  const PriceSet({
    required this.breaks,
    required this.inEffect,
    required this.planned,
    required this.validFrom,
  });
  
  factory PriceSet.fromJson(Map<String, Object?> json) => _$PriceSetFromJson(json);
  
  /// By `min_quantity`, smallest first.
  final List<PriceBreak> breaks;

  /// The set that applies today.
  @JsonKey(name: 'in_effect')
  final bool inEffect;

  /// The set has not started: it can still be replaced or deleted.
  final bool planned;
  @JsonKey(name: 'valid_from')
  final DateTime validFrom;

  Map<String, Object?> toJson() => _$PriceSetToJson(this);
}
