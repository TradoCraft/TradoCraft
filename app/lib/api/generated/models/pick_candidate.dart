// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'pick_candidate.g.dart';

@JsonSerializable()
class PickCandidate {
  const PickCandidate({
    required this.carrier,
    required this.customerName,
    required this.deliveryNoteId,
    required this.deliveryNoteNumber,
    required this.lineCount,
    required this.orderNumber,
    required this.warehouses,
    required this.zones,
    this.plannedDate,
  });
  
  factory PickCandidate.fromJson(Map<String, Object?> json) => _$PickCandidateFromJson(json);
  
  final String carrier;
  @JsonKey(name: 'customer_name')
  final String customerName;
  @JsonKey(name: 'delivery_note_id')
  final String deliveryNoteId;
  @JsonKey(name: 'delivery_note_number')
  final String deliveryNoteNumber;

  /// Lines (within the filter) that still have to be put on a pick list.
  @JsonKey(name: 'line_count')
  final int lineCount;
  @JsonKey(name: 'order_number')
  final String orderNumber;
  @JsonKey(includeIfNull: false,name: 'planned_date')
  final DateTime? plannedDate;

  /// The codes of the warehouses those lines are in.
  final List<String> warehouses;

  /// The zones those lines are in; an empty string for locations without a zone.
  final List<String> zones;

  Map<String, Object?> toJson() => _$PickCandidateToJson(this);
}
