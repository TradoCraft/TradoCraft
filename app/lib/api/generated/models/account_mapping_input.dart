// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'account_mapping_input.g.dart';

@JsonSerializable()
class AccountMappingInput {
  const AccountMappingInput({
    required this.accountId,
    required this.role,
    this.productFamilyId,
    this.productId,
    this.version,
  });
  
  factory AccountMappingInput.fromJson(Map<String, Object?> json) => _$AccountMappingInputFromJson(json);
  
  @JsonKey(name: 'account_id')
  final String accountId;
  @JsonKey(includeIfNull: false,name: 'product_family_id')
  final String? productFamilyId;
  @JsonKey(includeIfNull: false,name: 'product_id')
  final String? productId;
  final String role;

  /// The version that was read, for `PUT`.
  @JsonKey(includeIfNull: false)
  final int? version;

  Map<String, Object?> toJson() => _$AccountMappingInputToJson(this);
}
