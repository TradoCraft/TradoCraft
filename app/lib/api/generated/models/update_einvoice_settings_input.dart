// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'update_einvoice_settings_input.g.dart';

/// Payload to change the settings; omitted fields keep their value.
@JsonSerializable()
class UpdateEinvoiceSettingsInput {
  const UpdateEinvoiceSettingsInput({
    required this.iban,
    required this.peppolId,
    required this.requiredToPost,
    required this.zeroVatCategory,
    required this.zeroVatReason,
  });
  
  factory UpdateEinvoiceSettingsInput.fromJson(Map<String, Object?> json) => _$UpdateEinvoiceSettingsInputFromJson(json);
  
  /// The company's bank account. An empty string clears it. Posted invoices keep theirs.
  @JsonKey(includeIfNull: true)
  final String? iban;

  /// An empty string clears it.
  @JsonKey(includeIfNull: true,name: 'peppol_id')
  final String? peppolId;
  @JsonKey(includeIfNull: true,name: 'required_to_post')
  final bool? requiredToPost;

  /// `Z`, `E`, or an empty string for not decided.
  @JsonKey(includeIfNull: true,name: 'zero_vat_category')
  final String? zeroVatCategory;
  @JsonKey(includeIfNull: true,name: 'zero_vat_reason')
  final String? zeroVatReason;

  Map<String, Object?> toJson() => _$UpdateEinvoiceSettingsInputToJson(this);
}
