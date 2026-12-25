// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'create_pick_lists_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

CreatePickListsInput _$CreatePickListsInputFromJson(
  Map<String, dynamic> json,
) => CreatePickListsInput(
  deliveryNoteIds: (json['delivery_note_ids'] as List<dynamic>)
      .map((e) => e as String)
      .toList(),
  assignedTo: json['assigned_to'] as String?,
  notes: json['notes'] as String?,
  splitByZone: json['split_by_zone'] as bool?,
  warehouseId: json['warehouse_id'] as String?,
  zone: json['zone'] as String?,
);

Map<String, dynamic> _$CreatePickListsInputToJson(
  CreatePickListsInput instance,
) => <String, dynamic>{
  'assigned_to': ?instance.assignedTo,
  'delivery_note_ids': instance.deliveryNoteIds,
  'notes': ?instance.notes,
  'split_by_zone': ?instance.splitByZone,
  'warehouse_id': ?instance.warehouseId,
  'zone': ?instance.zone,
};
