// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'belgian_vat_line.g.dart';

/// An entry behind a grid, with its share.
@JsonSerializable()
class BelgianVatLine {
  const BelgianVatLine({
    required this.amount,
    required this.entryDate,
    required this.entryId,
    required this.memo,
    required this.number,
    required this.reference,
  });
  
  factory BelgianVatLine.fromJson(Map<String, Object?> json) => _$BelgianVatLineFromJson(json);
  
  final String amount;
  @JsonKey(name: 'entry_date')
  final DateTime entryDate;
  @JsonKey(name: 'entry_id')
  final String entryId;
  final String memo;
  final String number;
  final String reference;

  Map<String, Object?> toJson() => _$BelgianVatLineToJson(this);
}
