// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'depreciation_run.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

DepreciationRun _$DepreciationRunFromJson(Map<String, dynamic> json) =>
    DepreciationRun(
      amount: json['amount'] as String,
      more: json['more'] as bool,
      posted: (json['posted'] as num).toInt(),
      problems: (json['problems'] as List<dynamic>)
          .map((e) => DepreciationProblem.fromJson(e as Map<String, dynamic>))
          .toList(),
    );

Map<String, dynamic> _$DepreciationRunToJson(DepreciationRun instance) =>
    <String, dynamic>{
      'amount': instance.amount,
      'more': instance.more,
      'posted': instance.posted,
      'problems': instance.problems,
    };
