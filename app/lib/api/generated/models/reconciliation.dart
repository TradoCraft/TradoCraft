// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'reconciled_line.dart';

part 'reconciliation.g.dart';

@JsonSerializable()
class Reconciliation {
  const Reconciliation({
    required this.createdAt,
    required this.id,
    required this.lines,
    this.exchangeEntryId,
  });
  
  factory Reconciliation.fromJson(Map<String, Object?> json) => _$ReconciliationFromJson(json);
  
  @JsonKey(name: 'created_at')
  final DateTime createdAt;

  /// The exchange difference entry, when the lines were booked at different rates.
  @JsonKey(includeIfNull: false,name: 'exchange_entry_id')
  final String? exchangeEntryId;
  final String id;
  final List<ReconciledLine> lines;

  Map<String, Object?> toJson() => _$ReconciliationToJson(this);
}
