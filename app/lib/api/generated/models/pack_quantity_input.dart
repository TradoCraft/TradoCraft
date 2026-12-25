// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'pack_quantity_input.g.dart';

@JsonSerializable()
class PackQuantityInput {
  const PackQuantityInput({
    required this.quantity,
    this.expectedQuantity,
  });
  
  factory PackQuantityInput.fromJson(Map<String, Object?> json) => _$PackQuantityInputFromJson(json);
  
  /// How much of the line the client believes is in the package now. When it holds something.
  /// else, because somebody else packed too, the request is refused with `package_changed`.
  /// instead of overwriting that. Omitted: not checked.
  @JsonKey(includeIfNull: false,name: 'expected_quantity')
  final String? expectedQuantity;

  /// How much of the line is in the package, in the stock unit; 0 takes it out.
  final String quantity;

  Map<String, Object?> toJson() => _$PackQuantityInputToJson(this);
}
