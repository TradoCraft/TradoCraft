// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'bank_line.dart';
import 'bank_statement.dart';

part 'bank_statement_detail.g.dart';

@JsonSerializable()
class BankStatementDetail {
  const BankStatementDetail({
    required this.lines,
    required this.statement,
  });
  
  factory BankStatementDetail.fromJson(Map<String, Object?> json) => _$BankStatementDetailFromJson(json);
  
  final List<BankLine> lines;
  final BankStatement statement;

  Map<String, Object?> toJson() => _$BankStatementDetailToJson(this);
}
