// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'depreciation_preview.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

DepreciationPreview _$DepreciationPreviewFromJson(Map<String, dynamic> json) =>
    DepreciationPreview(
      amount: json['amount'] as String,
      automatic: json['automatic'] as bool,
      automaticProblem: json['automatic_problem'] as String,
      due: (json['due'] as List<dynamic>)
          .map((e) => DueDepreciation.fromJson(e as Map<String, dynamic>))
          .toList(),
      through: DateTime.parse(json['through'] as String),
    );

Map<String, dynamic> _$DepreciationPreviewToJson(
  DepreciationPreview instance,
) => <String, dynamic>{
  'amount': instance.amount,
  'automatic': instance.automatic,
  'automatic_problem': instance.automaticProblem,
  'due': instance.due,
  'through': instance.through.toIso8601String(),
};
