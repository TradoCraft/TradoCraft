// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'production_operation_slots.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ProductionOperationSlots _$ProductionOperationSlotsFromJson(
  Map<String, dynamic> json,
) => ProductionOperationSlots(
  from: DateTime.parse(json['from'] as String),
  slots: (json['slots'] as List<dynamic>)
      .map((e) => ProductionSlot.fromJson(e as Map<String, dynamic>))
      .toList(),
);

Map<String, dynamic> _$ProductionOperationSlotsToJson(
  ProductionOperationSlots instance,
) => <String, dynamic>{
  'from': instance.from.toIso8601String(),
  'slots': instance.slots,
};
