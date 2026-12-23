// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'statement_currency.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

StatementCurrency _$StatementCurrencyFromJson(Map<String, dynamic> json) =>
    StatementCurrency(
      currency: json['currency'] as String,
      items: (json['items'] as List<dynamic>)
          .map((e) => StatementItem.fromJson(e as Map<String, dynamic>))
          .toList(),
      overdue: json['overdue'] as String,
      total: json['total'] as String,
    );

Map<String, dynamic> _$StatementCurrencyToJson(StatementCurrency instance) =>
    <String, dynamic>{
      'currency': instance.currency,
      'items': instance.items,
      'overdue': instance.overdue,
      'total': instance.total,
    };
