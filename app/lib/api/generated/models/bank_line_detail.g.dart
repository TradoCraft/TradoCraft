// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'bank_line_detail.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

BankLineDetail _$BankLineDetailFromJson(Map<String, dynamic> json) =>
    BankLineDetail(
      account: json['account'] as String,
      amount: json['amount'] as String,
      communication: json['communication'] as String,
      name: json['name'] as String,
      reference: json['reference'] as String,
    );

Map<String, dynamic> _$BankLineDetailToJson(BankLineDetail instance) =>
    <String, dynamic>{
      'account': instance.account,
      'amount': instance.amount,
      'communication': instance.communication,
      'name': instance.name,
      'reference': instance.reference,
    };
