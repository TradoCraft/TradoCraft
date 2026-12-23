// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'confirm_bank_statement.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ConfirmBankStatement _$ConfirmBankStatementFromJson(
  Map<String, dynamic> json,
) => ConfirmBankStatement(
  lines: (json['lines'] as List<dynamic>)
      .map((e) => ConfirmedLine.fromJson(e as Map<String, dynamic>))
      .toList(),
);

Map<String, dynamic> _$ConfirmBankStatementToJson(
  ConfirmBankStatement instance,
) => <String, dynamic>{'lines': instance.lines};
