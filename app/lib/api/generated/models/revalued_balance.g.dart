// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'revalued_balance.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

RevaluedBalance _$RevaluedBalanceFromJson(Map<String, dynamic> json) =>
    RevaluedBalance(
      accountCode: json['account_code'] as String,
      accountId: json['account_id'] as String,
      accountName: json['account_name'] as String,
      booked: json['booked'] as String,
      currency: json['currency'] as String,
      gain: json['gain'] as String,
      loss: json['loss'] as String,
      open: json['open'] as String,
      rate: json['rate'] as String,
      rateDate: DateTime.parse(json['rate_date'] as String),
      value: json['value'] as String,
    );

Map<String, dynamic> _$RevaluedBalanceToJson(RevaluedBalance instance) =>
    <String, dynamic>{
      'account_code': instance.accountCode,
      'account_id': instance.accountId,
      'account_name': instance.accountName,
      'booked': instance.booked,
      'currency': instance.currency,
      'gain': instance.gain,
      'loss': instance.loss,
      'open': instance.open,
      'rate': instance.rate,
      'rate_date': instance.rateDate.toIso8601String(),
      'value': instance.value,
    };
