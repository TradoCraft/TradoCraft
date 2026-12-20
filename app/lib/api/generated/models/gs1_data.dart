// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'gs1_element.dart';

part 'gs1_data.g.dart';

/// A read element string with its warehouse elements at hand.
@JsonSerializable()
class Gs1Data {
  const Gs1Data({
    required this.elements,
    this.count,
    this.expiry,
    this.gtin,
    this.lot,
    this.serial,
    this.sscc,
  });
  
  factory Gs1Data.fromJson(Map<String, Object?> json) => _$Gs1DataFromJson(json);
  
  /// AI 37: count of trade items in a logistic unit (or AI 30, a variable count).
  @JsonKey(includeIfNull: false)
  final int? count;

  /// Every element in the order of the code.
  final List<Gs1Element> elements;

  /// AI 17: expiry date (a day `00` is the last day of the month).
  @JsonKey(includeIfNull: false)
  final DateTime? expiry;

  /// AI 01 (or 02, the GTIN of the contents): 14 digits.
  @JsonKey(includeIfNull: false)
  final String? gtin;

  /// AI 10: batch or lot number.
  @JsonKey(includeIfNull: false)
  final String? lot;

  /// AI 21: serial number.
  @JsonKey(includeIfNull: false)
  final String? serial;

  /// AI 00: serial shipping container code (18 digits).
  @JsonKey(includeIfNull: false)
  final String? sscc;

  Map<String, Object?> toJson() => _$Gs1DataToJson(this);
}
