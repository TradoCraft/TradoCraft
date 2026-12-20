// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'analytic_requirement_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AnalyticRequirementInput _$AnalyticRequirementInputFromJson(
  Map<String, dynamic> json,
) => AnalyticRequirementInput(
  dimensionId: json['dimension_id'] as String,
  accountId: json['account_id'] as String?,
  accountKind: json['account_kind'] as String?,
);

Map<String, dynamic> _$AnalyticRequirementInputToJson(
  AnalyticRequirementInput instance,
) => <String, dynamic>{
  'account_id': ?instance.accountId,
  'account_kind': ?instance.accountKind,
  'dimension_id': instance.dimensionId,
};
