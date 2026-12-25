// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'planned_depreciation.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PlannedDepreciation _$PlannedDepreciationFromJson(Map<String, dynamic> json) =>
    PlannedDepreciation(
      amount: json['amount'] as String,
      bookValue: json['book_value'] as String,
      monthEnd: DateTime.parse(json['month_end'] as String),
    );

Map<String, dynamic> _$PlannedDepreciationToJson(
  PlannedDepreciation instance,
) => <String, dynamic>{
  'amount': instance.amount,
  'book_value': instance.bookValue,
  'month_end': instance.monthEnd.toIso8601String(),
};
