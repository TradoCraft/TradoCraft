// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'new_budget_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

NewBudgetInput _$NewBudgetInputFromJson(Map<String, dynamic> json) =>
    NewBudgetInput(
      fiscalYearId: json['fiscal_year_id'] as String,
      name: json['name'] as String,
      copyFromId: json['copy_from_id'] as String?,
      notes: json['notes'] as String?,
      percentage: json['percentage'] as String?,
    );

Map<String, dynamic> _$NewBudgetInputToJson(NewBudgetInput instance) =>
    <String, dynamic>{
      'copy_from_id': ?instance.copyFromId,
      'fiscal_year_id': instance.fiscalYearId,
      'name': instance.name,
      'notes': ?instance.notes,
      'percentage': ?instance.percentage,
    };
