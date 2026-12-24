// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'statement_account.g.dart';

@JsonSerializable()
class StatementAccount {
  const StatementAccount({
    required this.accountId,
    required this.amounts,
    required this.code,
    required this.name,
  });
  
  factory StatementAccount.fromJson(Map<String, Object?> json) => _$StatementAccountFromJson(json);
  
  @JsonKey(name: 'account_id')
  final String accountId;

  /// One per column, on the side of its line.
  final List<String> amounts;
  final String code;
  final String name;

  Map<String, Object?> toJson() => _$StatementAccountToJson(this);
}
