// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'import_result.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ImportResult _$ImportResultFromJson(Map<String, dynamic> json) => ImportResult(
  certain: (json['certain'] as num).toInt(),
  skipped: (json['skipped'] as List<dynamic>).map((e) => e as String).toList(),
  statements: (json['statements'] as List<dynamic>)
      .map((e) => StatementSummary.fromJson(e as Map<String, dynamic>))
      .toList(),
  warnings: (json['warnings'] as List<dynamic>)
      .map((e) => e as String)
      .toList(),
);

Map<String, dynamic> _$ImportResultToJson(ImportResult instance) =>
    <String, dynamic>{
      'certain': instance.certain,
      'skipped': instance.skipped,
      'statements': instance.statements,
      'warnings': instance.warnings,
    };
