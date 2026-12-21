// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'posting_role.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PostingRole _$PostingRoleFromJson(Map<String, dynamic> json) => PostingRole(
  code: json['code'] as String,
  description: json['description'] as String,
  perProduct: json['per_product'] as bool,
);

Map<String, dynamic> _$PostingRoleToJson(PostingRole instance) =>
    <String, dynamic>{
      'code': instance.code,
      'description': instance.description,
      'per_product': instance.perProduct,
    };
