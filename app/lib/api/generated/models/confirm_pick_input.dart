// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'confirm_pick_input.g.dart';

@JsonSerializable()
class ConfirmPickInput {
  const ConfirmPickInput({
    required this.quantity,
    this.locationId,
    this.lotId,
    this.serialUnitId,
    this.shortAction,
    this.shortNote,
    this.shortReason,
  });
  
  factory ConfirmPickInput.fromJson(Map<String, Object?> json) => _$ConfirmPickInputFromJson(json);
  
  /// The scanned location; refused when it is not the location of the line.
  @JsonKey(includeIfNull: false,name: 'location_id')
  final String? locationId;

  /// The scanned lot. Needed for a lot-tracked product when something was picked and the line has.
  /// no lot yet; must be the lot of the line when it has one.
  @JsonKey(includeIfNull: false,name: 'lot_id')
  final String? lotId;

  /// What was taken, in the stock unit; 0 when nothing was there.
  final String quantity;

  /// The scanned serial unit. Needed for a serial-tracked product when something was picked,.
  /// unless the line has one.
  @JsonKey(includeIfNull: false,name: 'serial_unit_id')
  final String? serialUnitId;

  /// What to do with the rest of a short pick: `back_order` (default; it stays open on the.
  /// order for a next delivery) or `reallocate` (look for it at other places in the warehouse.
  /// and add those picks to the list; what is not found is left for a next delivery).
  @JsonKey(includeIfNull: false,name: 'short_action')
  final String? shortAction;
  @JsonKey(includeIfNull: false,name: 'short_note')
  final String? shortNote;

  /// Needed when less was picked: not_found | too_few | damaged | other
  @JsonKey(includeIfNull: false,name: 'short_reason')
  final String? shortReason;

  Map<String, Object?> toJson() => _$ConfirmPickInputToJson(this);
}
