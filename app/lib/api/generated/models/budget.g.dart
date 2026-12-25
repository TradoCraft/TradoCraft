// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'budget.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

Budget _$BudgetFromJson(Map<String, dynamic> json) => Budget(
  expense: json['expense'] as String,
  fiscalYearId: json['fiscal_year_id'] as String,
  fiscalYearName: json['fiscal_year_name'] as String,
  id: json['id'] as String,
  income: json['income'] as String,
  name: json['name'] as String,
  notes: json['notes'] as String,
  status: json['status'] as String,
  updatedAt: DateTime.parse(json['updated_at'] as String),
  version: (json['version'] as num).toInt(),
  approvedAt: json['approved_at'] == null
      ? null
      : DateTime.parse(json['approved_at'] as String),
);

Map<String, dynamic> _$BudgetToJson(Budget instance) => <String, dynamic>{
  'approved_at': ?instance.approvedAt?.toIso8601String(),
  'expense': instance.expense,
  'fiscal_year_id': instance.fiscalYearId,
  'fiscal_year_name': instance.fiscalYearName,
  'id': instance.id,
  'income': instance.income,
  'name': instance.name,
  'notes': instance.notes,
  'status': instance.status,
  'updated_at': instance.updatedAt.toIso8601String(),
  'version': instance.version,
};
