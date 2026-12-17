// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'column_pair.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ColumnPair _$ColumnPairFromJson(Map<String, dynamic> json) => ColumnPair(
  field: json['field'] as String,
  column: json['column'] as String?,
  dateFormat: json['date_format'] as String?,
  lookup: json['lookup'] == null
      ? null
      : Lookup.fromJson(json['lookup'] as Map<String, dynamic>),
  translate: json['translate'] == null
      ? null
      : Translate.fromJson(json['translate'] as Map<String, dynamic>),
  value: json['value'] as String?,
);

Map<String, dynamic> _$ColumnPairToJson(ColumnPair instance) =>
    <String, dynamic>{
      'column': ?instance.column,
      'date_format': ?instance.dateFormat,
      'field': instance.field,
      'lookup': ?instance.lookup,
      'translate': ?instance.translate,
      'value': ?instance.value,
    };
