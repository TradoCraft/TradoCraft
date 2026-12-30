// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'production_slot.dart';

part 'production_operation_slots.g.dart';

@JsonSerializable()
class ProductionOperationSlots {
  const ProductionOperationSlots({
    required this.from,
    required this.slots,
  });
  
  factory ProductionOperationSlots.fromJson(Map<String, Object?> json) => _$ProductionOperationSlotsFromJson(json);
  
  /// The day the search started on: not before today, the previous operation of the order and.
  /// the subassemblies it waits for.
  final DateTime from;

  /// The one that is done first comes first. A work centre with nothing free in the next two.
  /// years is left out.
  final List<ProductionSlot> slots;

  Map<String, Object?> toJson() => _$ProductionOperationSlotsToJson(this);
}
