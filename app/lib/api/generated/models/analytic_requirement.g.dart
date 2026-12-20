// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'analytic_requirement.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AnalyticRequirement _$AnalyticRequirementFromJson(Map<String, dynamic> json) =>
    AnalyticRequirement(
      dimensionCode: json['dimension_code'] as String,
      dimensionId: json['dimension_id'] as String,
      id: json['id'] as String,
      accountCode: json['account_code'] as String?,
      accountId: json['account_id'] as String?,
      accountKind: json['account_kind'] as String?,
    );

Map<String, dynamic> _$AnalyticRequirementToJson(
  AnalyticRequirement instance,
) => <String, dynamic>{
  'account_code': ?instance.accountCode,
  'account_id': ?instance.accountId,
  'account_kind': ?instance.accountKind,
  'dimension_code': instance.dimensionCode,
  'dimension_id': instance.dimensionId,
  'id': instance.id,
};
