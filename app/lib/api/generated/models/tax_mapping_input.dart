// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'tax_mapping_input.g.dart';

@JsonSerializable()
class TaxMappingInput {
  const TaxMappingInput({
    required this.direction,
    required this.vatRate,
    required this.vatRegime,
    this.accountId,
    this.baseTags,
    this.dueAccountId,
    this.dueTags,
    this.taxCode,
    this.taxTags,
    this.version,
  });
  
  factory TaxMappingInput.fromJson(Map<String, Object?> json) => _$TaxMappingInputFromJson(json);
  
  @JsonKey(includeIfNull: false,name: 'account_id')
  final String? accountId;
  @JsonKey(includeIfNull: false,name: 'base_tags')
  final List<String>? baseTags;
  final String direction;

  /// Only for purchases without VAT, with a rate.
  @JsonKey(includeIfNull: false,name: 'due_account_id')
  final String? dueAccountId;
  @JsonKey(includeIfNull: false,name: 'due_tags')
  final List<String>? dueTags;
  @JsonKey(includeIfNull: false,name: 'tax_code')
  final String? taxCode;
  @JsonKey(includeIfNull: false,name: 'tax_tags')
  final List<String>? taxTags;
  @JsonKey(name: 'vat_rate')
  final String vatRate;
  @JsonKey(name: 'vat_regime')
  final String vatRegime;

  /// The version that was read, for `PUT`.
  @JsonKey(includeIfNull: false)
  final int? version;

  Map<String, Object?> toJson() => _$TaxMappingInputToJson(this);
}
