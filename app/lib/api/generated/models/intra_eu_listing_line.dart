// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'intra_eu_listing_line.g.dart';

@JsonSerializable()
class IntraEuListingLine {
  const IntraEuListingLine({
    required this.amount,
    required this.code,
    required this.customerId,
    required this.name,
    required this.vatNumber,
    this.corrects,
  });
  
  factory IntraEuListingLine.fromJson(Map<String, Object?> json) => _$IntraEuListingLineFromJson(json);
  
  final String amount;

  /// L (goods) | S (services)
  final String code;

  /// The earlier period this corrects, such as 2027-03 or 2027-Q1.
  @JsonKey(includeIfNull: false)
  final String? corrects;

  /// The customer, or the first of those with this VAT number.
  @JsonKey(name: 'customer_id')
  final String customerId;
  final String name;

  /// With the two letters of the country.
  @JsonKey(name: 'vat_number')
  final String vatNumber;

  Map<String, Object?> toJson() => _$IntraEuListingLineToJson(this);
}
