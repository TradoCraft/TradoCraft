// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'trial_balance_line.g.dart';

@JsonSerializable()
class TrialBalanceLine {
  const TrialBalanceLine({
    required this.accountId,
    required this.closing,
    required this.code,
    required this.credit,
    required this.debit,
    required this.kind,
    required this.name,
    required this.opening,
  });
  
  factory TrialBalanceLine.fromJson(Map<String, Object?> json) => _$TrialBalanceLineFromJson(json);
  
  @JsonKey(name: 'account_id')
  final String accountId;

  /// opening + debit - credit
  final String closing;
  final String code;
  final String credit;
  final String debit;
  final String kind;
  final String name;

  /// Debit minus credit before the first period.
  final String opening;

  Map<String, Object?> toJson() => _$TrialBalanceLineToJson(this);
}
