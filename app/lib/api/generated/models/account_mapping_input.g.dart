// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'account_mapping_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AccountMappingInput _$AccountMappingInputFromJson(Map<String, dynamic> json) =>
    AccountMappingInput(
      accountId: json['account_id'] as String,
      role: json['role'] as String,
      productFamilyId: json['product_family_id'] as String?,
      productId: json['product_id'] as String?,
      version: (json['version'] as num?)?.toInt(),
    );

Map<String, dynamic> _$AccountMappingInputToJson(
  AccountMappingInput instance,
) => <String, dynamic>{
  'account_id': instance.accountId,
  'product_family_id': ?instance.productFamilyId,
  'product_id': ?instance.productId,
  'role': instance.role,
  'version': ?instance.version,
};
