// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'serial_count_unit.g.dart';

@JsonSerializable()
class SerialCountUnit {
  const SerialCountUnit({
    required this.productCode,
    required this.productId,
    required this.productName,
    required this.result,
    required this.serialNumber,
    required this.serialUnitId,
    required this.unitStatus,
    this.action,
    this.foundAt,
    this.foundByName,
    this.location,
    this.movedTo,
  });
  
  factory SerialCountUnit.fromJson(Map<String, Object?> json) => _$SerialCountUnitFromJson(json);
  
  /// What was decided about a missing unit: scrap | move | keep
  @JsonKey(includeIfNull: false)
  final String? action;

  /// When it was scanned; empty for a unit that was not.
  @JsonKey(includeIfNull: false,name: 'found_at')
  final DateTime? foundAt;
  @JsonKey(includeIfNull: false,name: 'found_by_name')
  final String? foundByName;

  /// Where the system has the unit, or had it when the count was closed.
  @JsonKey(includeIfNull: false)
  final String? location;

  /// Where the count moved the unit.
  @JsonKey(includeIfNull: false,name: 'moved_to')
  final String? movedTo;
  @JsonKey(name: 'product_code')
  final String productCode;
  @JsonKey(name: 'product_id')
  final String productId;
  @JsonKey(name: 'product_name')
  final String productName;

  /// Not scanned: `missing`, or `left` when it left the location during the count. Scanned:.
  /// `here` (as it should be), `elsewhere` (the system has it at `location`), `unlocated` (in.
  /// stock without a location), `scrapped` (written off before), `unavailable` (delivered, built.
  /// in or on its way: nothing is posted) or `moved` (it moved after it was scanned).
  final String result;
  @JsonKey(name: 'serial_number')
  final String serialNumber;
  @JsonKey(name: 'serial_unit_id')
  final String serialUnitId;

  /// The status of the unit now: in_stock | built_in | delivered | installed | scrapped
  @JsonKey(name: 'unit_status')
  final String unitStatus;

  Map<String, Object?> toJson() => _$SerialCountUnitToJson(this);
}
