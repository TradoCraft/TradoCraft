// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'bank_statement_detail.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

BankStatementDetail _$BankStatementDetailFromJson(Map<String, dynamic> json) =>
    BankStatementDetail(
      lines: (json['lines'] as List<dynamic>)
          .map((e) => BankLine.fromJson(e as Map<String, dynamic>))
          .toList(),
      statement: BankStatement.fromJson(
        json['statement'] as Map<String, dynamic>,
      ),
    );

Map<String, dynamic> _$BankStatementDetailToJson(
  BankStatementDetail instance,
) => <String, dynamic>{
  'lines': instance.lines,
  'statement': instance.statement,
};
