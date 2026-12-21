// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'account_mapping.g.dart';

@JsonSerializable()
class AccountMapping {
  const AccountMapping({
    required this.accountCode,
    required this.accountId,
    required this.accountName,
    required this.id,
    required this.role,
    required this.version,
    this.productFamilyId,
    this.productId,
  });
  
  factory AccountMapping.fromJson(Map<String, Object?> json) => _$AccountMappingFromJson(json);
  
  @JsonKey(name: 'account_code')
  final String accountCode;
  @JsonKey(name: 'account_id')
  final String accountId;
  @JsonKey(name: 'account_name')
  final String accountName;
  final String id;

  /// Set when the mapping is for one product family.
  @JsonKey(includeIfNull: false,name: 'product_family_id')
  final String? productFamilyId;

  /// Set when the mapping is for one product.
  @JsonKey(includeIfNull: false,name: 'product_id')
  final String? productId;

  /// One of the posting roles, such as `sales_goods`.
  final String role;
  final int version;

  Map<String, Object?> toJson() => _$AccountMappingToJson(this);
}
