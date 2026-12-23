// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'proposed_run.g.dart';

@JsonSerializable()
class ProposedRun {
  const ProposedRun({
    required this.executionDate,
    required this.id,
    required this.number,
    required this.paymentCount,
  });
  
  factory ProposedRun.fromJson(Map<String, Object?> json) => _$ProposedRunFromJson(json);
  
  @JsonKey(name: 'execution_date')
  final DateTime executionDate;
  final String id;
  final String number;
  @JsonKey(name: 'payment_count')
  final int paymentCount;

  Map<String, Object?> toJson() => _$ProposedRunToJson(this);
}
