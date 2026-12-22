// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'einvoice_unit_input.g.dart';

@JsonSerializable()
class EinvoiceUnitInput {
  const EinvoiceUnitInput({
    required this.code,
    this.uneceCode,
  });
  
  factory EinvoiceUnitInput.fromJson(Map<String, Object?> json) => _$EinvoiceUnitInputFromJson(json);
  
  /// The unit's own code.
  final String code;

  /// The UN/ECE code (`H87` is a piece). Null or empty clears it.
  @JsonKey(includeIfNull: false,name: 'unece_code')
  final String? uneceCode;

  Map<String, Object?> toJson() => _$EinvoiceUnitInputToJson(this);
}
