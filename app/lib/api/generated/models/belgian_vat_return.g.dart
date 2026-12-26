// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'belgian_vat_return.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

BelgianVatReturn _$BelgianVatReturnFromJson(Map<String, dynamic> json) =>
    BelgianVatReturn(
      balance: json['balance'] as String,
      currency: json['currency'] as String,
      deductible: json['deductible'] as String,
      due: json['due'] as String,
      fiscalYearId: json['fiscal_year_id'] as String,
      fromDate: DateTime.parse(json['from_date'] as String),
      grids: (json['grids'] as List<dynamic>)
          .map((e) => BelgianVatGrid.fromJson(e as Map<String, dynamic>))
          .toList(),
      problems: (json['problems'] as List<dynamic>)
          .map((e) => BelgianVatProblem.fromJson(e as Map<String, dynamic>))
          .toList(),
      toDate: DateTime.parse(json['to_date'] as String),
    );

Map<String, dynamic> _$BelgianVatReturnToJson(BelgianVatReturn instance) =>
    <String, dynamic>{
      'balance': instance.balance,
      'currency': instance.currency,
      'deductible': instance.deductible,
      'due': instance.due,
      'fiscal_year_id': instance.fiscalYearId,
      'from_date': instance.fromDate.toIso8601String(),
      'grids': instance.grids,
      'problems': instance.problems,
      'to_date': instance.toDate.toIso8601String(),
    };
