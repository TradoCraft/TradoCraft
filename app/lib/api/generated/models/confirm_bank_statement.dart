// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'confirmed_line.dart';

part 'confirm_bank_statement.g.dart';

@JsonSerializable()
class ConfirmBankStatement {
  const ConfirmBankStatement({
    required this.lines,
  });
  
  factory ConfirmBankStatement.fromJson(Map<String, Object?> json) => _$ConfirmBankStatementFromJson(json);
  
  /// The certain movements that were looked at.
  final List<ConfirmedLine> lines;

  Map<String, Object?> toJson() => _$ConfirmBankStatementToJson(this);
}
