// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'execute_payment_run_input.g.dart';

@JsonSerializable()
class ExecutePaymentRunInput {
  const ExecutePaymentRunInput({
    required this.date,
  });
  
  factory ExecutePaymentRunInput.fromJson(Map<String, Object?> json) => _$ExecutePaymentRunInputFromJson(json);
  
  /// The day the bank booked the payments.
  final DateTime date;

  Map<String, Object?> toJson() => _$ExecutePaymentRunInputToJson(this);
}
