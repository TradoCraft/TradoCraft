// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'price_break.dart';

part 'price_set_input.g.dart';

/// Payload to store one price set.
@JsonSerializable()
class PriceSetInput {
  const PriceSetInput({
    required this.breaks,
    required this.validFrom,
  });
  
  factory PriceSetInput.fromJson(Map<String, Object?> json) => _$PriceSetInputFromJson(json);
  
  final List<PriceBreak> breaks;
  @JsonKey(name: 'valid_from')
  final DateTime validFrom;

  Map<String, Object?> toJson() => _$PriceSetInputToJson(this);
}
