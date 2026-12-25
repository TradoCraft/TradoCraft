// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'depreciation_problem.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

DepreciationProblem _$DepreciationProblemFromJson(Map<String, dynamic> json) =>
    DepreciationProblem(
      assetId: json['asset_id'] as String,
      message: json['message'] as String,
      number: json['number'] as String,
    );

Map<String, dynamic> _$DepreciationProblemToJson(
  DepreciationProblem instance,
) => <String, dynamic>{
  'asset_id': instance.assetId,
  'message': instance.message,
  'number': instance.number,
};
