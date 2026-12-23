// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'aged_balances.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AgedBalances _$AgedBalancesFromJson(Map<String, dynamic> json) => AgedBalances(
  accounts: (json['accounts'] as List<dynamic>)
      .map((e) => AgedAccount.fromJson(e as Map<String, dynamic>))
      .toList(),
  currency: json['currency'] as String,
  day: DateTime.parse(json['day'] as String),
  days: (json['days'] as List<dynamic>).map((e) => (e as num).toInt()).toList(),
  notDue: json['not_due'] as String,
  overdue: (json['overdue'] as List<dynamic>).map((e) => e as String).toList(),
  partners: (json['partners'] as List<dynamic>)
      .map((e) => AgedPartner.fromJson(e as Map<String, dynamic>))
      .toList(),
  total: json['total'] as String,
);

Map<String, dynamic> _$AgedBalancesToJson(AgedBalances instance) =>
    <String, dynamic>{
      'accounts': instance.accounts,
      'currency': instance.currency,
      'day': instance.day.toIso8601String(),
      'days': instance.days,
      'not_due': instance.notDue,
      'overdue': instance.overdue,
      'partners': instance.partners,
      'total': instance.total,
    };
