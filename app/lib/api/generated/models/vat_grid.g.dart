// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'vat_grid.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

VatGrid _$VatGridFromJson(Map<String, dynamic> json) => VatGrid(
  balance: json['balance'] as String,
  credit: json['credit'] as String,
  debit: json['debit'] as String,
  lineCount: (json['line_count'] as num).toInt(),
  tag: json['tag'] as String,
);

Map<String, dynamic> _$VatGridToJson(VatGrid instance) => <String, dynamic>{
  'balance': instance.balance,
  'credit': instance.credit,
  'debit': instance.debit,
  'line_count': instance.lineCount,
  'tag': instance.tag,
};
