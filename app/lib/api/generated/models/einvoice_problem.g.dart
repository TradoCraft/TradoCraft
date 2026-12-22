// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'einvoice_problem.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

EinvoiceProblem _$EinvoiceProblemFromJson(Map<String, dynamic> json) =>
    EinvoiceProblem(
      code: json['code'] as String,
      fix: EinvoiceFix.fromJson(json['fix'] as String),
      message: json['message'] as String,
      line: (json['line'] as num?)?.toInt(),
      value: json['value'] as String?,
    );

Map<String, dynamic> _$EinvoiceProblemToJson(EinvoiceProblem instance) =>
    <String, dynamic>{
      'code': instance.code,
      'fix': instance.fix,
      'line': ?instance.line,
      'message': instance.message,
      'value': ?instance.value,
    };
