// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'budget_line_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

BudgetLineInput _$BudgetLineInputFromJson(Map<String, dynamic> json) =>
    BudgetLineInput(
      accountId: json['account_id'] as String,
      amounts: (json['amounts'] as List<dynamic>?)
          ?.map((e) => e as String)
          .toList(),
      analytics: (json['analytics'] as List<dynamic>?)
          ?.map((e) => e as String)
          .toList(),
      notes: json['notes'] as String?,
      version: (json['version'] as num?)?.toInt(),
      yearAmount: json['year_amount'] as String?,
    );

Map<String, dynamic> _$BudgetLineInputToJson(BudgetLineInput instance) =>
    <String, dynamic>{
      'account_id': instance.accountId,
      'amounts': ?instance.amounts,
      'analytics': ?instance.analytics,
      'notes': ?instance.notes,
      'version': ?instance.version,
      'year_amount': ?instance.yearAmount,
    };
