// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'budget_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

BudgetInput _$BudgetInputFromJson(Map<String, dynamic> json) => BudgetInput(
  name: json['name'] as String,
  notes: json['notes'] as String?,
  version: (json['version'] as num?)?.toInt(),
);

Map<String, dynamic> _$BudgetInputToJson(BudgetInput instance) =>
    <String, dynamic>{
      'name': instance.name,
      'notes': ?instance.notes,
      'version': ?instance.version,
    };
