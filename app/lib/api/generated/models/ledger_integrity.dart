// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'ledger_balance_difference.dart';
import 'unbalanced_entry.dart';

part 'ledger_integrity.g.dart';

@JsonSerializable()
class LedgerIntegrity {
  const LedgerIntegrity({
    required this.accountDifferences,
    required this.analyticDifferences,
    required this.ok,
    required this.unbalancedEntries,
  });
  
  factory LedgerIntegrity.fromJson(Map<String, Object?> json) => _$LedgerIntegrityFromJson(json);
  
  @JsonKey(name: 'account_differences')
  final List<LedgerBalanceDifference> accountDifferences;
  @JsonKey(name: 'analytic_differences')
  final List<LedgerBalanceDifference> analyticDifferences;

  /// True when the projections match the lines and every posted entry balances.
  final bool ok;
  @JsonKey(name: 'unbalanced_entries')
  final List<UnbalancedEntry> unbalancedEntries;

  Map<String, Object?> toJson() => _$LedgerIntegrityToJson(this);
}
