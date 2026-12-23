// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'statement_column.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

StatementColumn _$StatementColumnFromJson(Map<String, dynamic> json) =>
    StatementColumn(
      columnType: json['column_type'] as String,
      fromDate: DateTime.parse(json['from_date'] as String),
      toDate: DateTime.parse(json['to_date'] as String),
      analyticAccountId: json['analytic_account_id'] as String?,
      analyticName: json['analytic_name'] as String?,
    );

Map<String, dynamic> _$StatementColumnToJson(StatementColumn instance) =>
    <String, dynamic>{
      'analytic_account_id': ?instance.analyticAccountId,
      'analytic_name': ?instance.analyticName,
      'column_type': instance.columnType,
      'from_date': instance.fromDate.toIso8601String(),
      'to_date': instance.toDate.toIso8601String(),
    };
