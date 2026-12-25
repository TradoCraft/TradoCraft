// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'budget_line.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

BudgetLine _$BudgetLineFromJson(Map<String, dynamic> json) => BudgetLine(
  accountCode: json['account_code'] as String,
  accountId: json['account_id'] as String,
  accountKind: json['account_kind'] as String,
  accountName: json['account_name'] as String,
  amounts: (json['amounts'] as List<dynamic>).map((e) => e as String).toList(),
  analytics: (json['analytics'] as List<dynamic>)
      .map((e) => BudgetAnalytic.fromJson(e as Map<String, dynamic>))
      .toList(),
  id: json['id'] as String,
  notes: json['notes'] as String,
  total: json['total'] as String,
  version: (json['version'] as num).toInt(),
);

Map<String, dynamic> _$BudgetLineToJson(BudgetLine instance) =>
    <String, dynamic>{
      'account_code': instance.accountCode,
      'account_id': instance.accountId,
      'account_kind': instance.accountKind,
      'account_name': instance.accountName,
      'amounts': instance.amounts,
      'analytics': instance.analytics,
      'id': instance.id,
      'notes': instance.notes,
      'total': instance.total,
      'version': instance.version,
    };
