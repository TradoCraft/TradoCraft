// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'payment_run.dart';

part 'payment_run_created.g.dart';

@JsonSerializable()
class PaymentRunCreated {
  const PaymentRunCreated({
    required this.run,
    required this.skipped,
  });
  
  factory PaymentRunCreated.fromJson(Map<String, Object?> json) => _$PaymentRunCreatedFromJson(json);
  
  final PaymentRun run;

  /// Suppliers with invoices due that the run does not pay, and why.
  final List<String> skipped;

  Map<String, Object?> toJson() => _$PaymentRunCreatedToJson(this);
}
