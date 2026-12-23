// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'aged_account.g.dart';

/// An account of the report with its balance in the trial balance.
@JsonSerializable()
class AgedAccount {
  const AgedAccount({
    required this.accountId,
    required this.balance,
    required this.code,
    required this.name,
    required this.open,
  });
  
  factory AgedAccount.fromJson(Map<String, Object?> json) => _$AgedAccountFromJson(json);
  
  @JsonKey(name: 'account_id')
  final String accountId;

  /// Its balance on that day, from every posted line. The same as `open`, unless something is.
  /// wrong in the ledger.
  final String balance;
  final String code;
  final String name;

  /// What its items leave open.
  final String open;

  Map<String, Object?> toJson() => _$AgedAccountToJson(this);
}
