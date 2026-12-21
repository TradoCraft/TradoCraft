// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'tax_mapping.g.dart';

@JsonSerializable()
class TaxMapping {
  const TaxMapping({
    required this.baseTags,
    required this.direction,
    required this.id,
    required this.taxCode,
    required this.taxTags,
    required this.vatRate,
    required this.vatRegime,
    required this.version,
    this.accountId,
  });
  
  factory TaxMapping.fromJson(Map<String, Object?> json) => _$TaxMappingFromJson(json);
  
  /// The VAT account. Only needed when there is VAT to post.
  @JsonKey(includeIfNull: false,name: 'account_id')
  final String? accountId;

  /// Tax grid tags of the base (net) lines.
  @JsonKey(name: 'base_tags')
  final List<String> baseTags;

  /// sales | purchase
  final String direction;
  final String id;
  @JsonKey(name: 'tax_code')
  final String taxCode;

  /// Tax grid tags of the VAT line.
  @JsonKey(name: 'tax_tags')
  final List<String> taxTags;

  /// The rate charged; 0 for the regimes without VAT.
  @JsonKey(name: 'vat_rate')
  final String vatRate;

  /// domestic | domestic_reverse_charge | intra_eu | outside_eu
  @JsonKey(name: 'vat_regime')
  final String vatRegime;
  final int version;

  Map<String, Object?> toJson() => _$TaxMappingToJson(this);
}
