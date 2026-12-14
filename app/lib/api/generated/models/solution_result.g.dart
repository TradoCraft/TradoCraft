// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'solution_result.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

SolutionResult _$SolutionResultFromJson(Map<String, dynamic> json) =>
    SolutionResult(
      applicable: json['applicable'] as bool,
      errors: (json['errors'] as num).toInt(),
      id: json['id'] as String,
      issues: (json['issues'] as List<dynamic>)
          .map((e) => Issue.fromJson(e as Map<String, dynamic>))
          .toList(),
      label: json['label'] as String,
      lines: (json['lines'] as List<dynamic>)
          .map((e) => Line.fromJson(e as Map<String, dynamic>))
          .toList(),
      recommended: json['recommended'] as bool,
      selected: json['selected'] as bool,
      score: json['score'] as String?,
    );

Map<String, dynamic> _$SolutionResultToJson(SolutionResult instance) =>
    <String, dynamic>{
      'applicable': instance.applicable,
      'errors': instance.errors,
      'id': instance.id,
      'issues': instance.issues,
      'label': instance.label,
      'lines': instance.lines,
      'recommended': instance.recommended,
      'score': ?instance.score,
      'selected': instance.selected,
    };
