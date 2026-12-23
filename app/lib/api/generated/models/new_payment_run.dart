// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'new_payment_run.g.dart';

@JsonSerializable()
class NewPaymentRun {
  const NewPaymentRun({
    required this.bankAccountId,
    required this.dueBy,
    required this.executionDate,
  });
  
  factory NewPaymentRun.fromJson(Map<String, Object?> json) => _$NewPaymentRunFromJson(json);
  
  /// One of the company's bank accounts, in euros.
  @JsonKey(name: 'bank_account_id')
  final String bankAccountId;

  /// Pays the approved invoices due by this date.
  @JsonKey(name: 'due_by')
  final DateTime dueBy;

  /// When the bank is to pay: today or later, at most a year ahead.
  @JsonKey(name: 'execution_date')
  final DateTime executionDate;

  Map<String, Object?> toJson() => _$NewPaymentRunToJson(this);
}
