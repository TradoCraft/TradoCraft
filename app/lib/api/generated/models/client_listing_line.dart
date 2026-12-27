// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'client_listing_line.g.dart';

@JsonSerializable()
class ClientListingLine {
  const ClientListingLine({
    required this.customerId,
    required this.name,
    required this.turnover,
    required this.vat,
    required this.vatNumber,
  });
  
  factory ClientListingLine.fromJson(Map<String, Object?> json) => _$ClientListingLineFromJson(json);
  
  /// The customer, or the first of those with this VAT number.
  @JsonKey(name: 'customer_id')
  final String customerId;
  final String name;
  final String turnover;
  final String vat;
  @JsonKey(name: 'vat_number')
  final String vatNumber;

  Map<String, Object?> toJson() => _$ClientListingLineToJson(this);
}
