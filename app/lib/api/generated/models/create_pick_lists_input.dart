// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'create_pick_lists_input.g.dart';

@JsonSerializable()
class CreatePickListsInput {
  const CreatePickListsInput({
    required this.deliveryNoteIds,
    this.assignedTo,
    this.notes,
    this.splitByZone,
    this.warehouseId,
    this.zone,
  });
  
  factory CreatePickListsInput.fromJson(Map<String, Object?> json) => _$CreatePickListsInputFromJson(json);
  
  /// Who picks; anybody when omitted.
  @JsonKey(includeIfNull: false,name: 'assigned_to')
  final String? assignedTo;

  /// The planned delivery notes to pick together (at most 200).
  @JsonKey(name: 'delivery_note_ids')
  final List<String> deliveryNoteIds;
  @JsonKey(includeIfNull: false)
  final String? notes;

  /// One list per zone, so that several people can pick the wave at the same time.
  @JsonKey(includeIfNull: false,name: 'split_by_zone')
  final bool? splitByZone;

  /// Only what is in this warehouse. Without it there is one list per warehouse.
  @JsonKey(includeIfNull: false,name: 'warehouse_id')
  final String? warehouseId;

  /// Only what is in this zone.
  @JsonKey(includeIfNull: false)
  final String? zone;

  Map<String, Object?> toJson() => _$CreatePickListsInputToJson(this);
}
