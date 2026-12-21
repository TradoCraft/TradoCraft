// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'account_ledger_line.dart';

part 'account_ledger.g.dart';

@JsonSerializable()
class AccountLedger {
  const AccountLedger({
    required this.accountId,
    required this.closing,
    required this.code,
    required this.lines,
    required this.name,
    required this.opening,
    required this.truncated,
  });
  
  factory AccountLedger.fromJson(Map<String, Object?> json) => _$AccountLedgerFromJson(json);
  
  @JsonKey(name: 'account_id')
  final String accountId;
  final String closing;
  final String code;
  final List<AccountLedgerLine> lines;
  final String name;
  final String opening;

  /// True when there were more lines than the 5000 returned; `closing` still counts them all.
  final bool truncated;

  Map<String, Object?> toJson() => _$AccountLedgerToJson(this);
}
