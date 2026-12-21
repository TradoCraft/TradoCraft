// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'account_mapping.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AccountMapping _$AccountMappingFromJson(Map<String, dynamic> json) =>
    AccountMapping(
      accountCode: json['account_code'] as String,
      accountId: json['account_id'] as String,
      accountName: json['account_name'] as String,
      id: json['id'] as String,
      role: json['role'] as String,
      version: (json['version'] as num).toInt(),
      productFamilyId: json['product_family_id'] as String?,
      productId: json['product_id'] as String?,
    );

Map<String, dynamic> _$AccountMappingToJson(AccountMapping instance) =>
    <String, dynamic>{
      'account_code': instance.accountCode,
      'account_id': instance.accountId,
      'account_name': instance.accountName,
      'id': instance.id,
      'product_family_id': ?instance.productFamilyId,
      'product_id': ?instance.productId,
      'role': instance.role,
      'version': instance.version,
    };
