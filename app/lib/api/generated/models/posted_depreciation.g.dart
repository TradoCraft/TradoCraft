// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'posted_depreciation.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PostedDepreciation _$PostedDepreciationFromJson(Map<String, dynamic> json) =>
    PostedDepreciation(
      amount: json['amount'] as String,
      entryDate: DateTime.parse(json['entry_date'] as String),
      entryId: json['entry_id'] as String,
      id: json['id'] as String,
      monthEnd: DateTime.parse(json['month_end'] as String),
      entryNumber: json['entry_number'] as String?,
    );

Map<String, dynamic> _$PostedDepreciationToJson(PostedDepreciation instance) =>
    <String, dynamic>{
      'amount': instance.amount,
      'entry_date': instance.entryDate.toIso8601String(),
      'entry_id': instance.entryId,
      'entry_number': ?instance.entryNumber,
      'id': instance.id,
      'month_end': instance.monthEnd.toIso8601String(),
    };
