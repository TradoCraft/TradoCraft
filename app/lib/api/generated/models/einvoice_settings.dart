// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'einvoice_settings.g.dart';

/// How the company makes electronic invoices.
@JsonSerializable()
class EinvoiceSettings {
  const EinvoiceSettings({
    required this.peppolId,
    required this.requiredToPost,
    required this.zeroVatReason,
    this.effectivePeppolId,
    this.iban,
    this.updatedAt,
    this.zeroVatCategory,
  });
  
  factory EinvoiceSettings.fromJson(Map<String, Object?> json) => _$EinvoiceSettingsFromJson(json);
  
  /// The address in use: the one above, or the one that follows from the VAT number.
  @JsonKey(includeIfNull: false,name: 'effective_peppol_id')
  final String? effectivePeppolId;

  /// The bank account customers pay to, printed on invoices and written in electronic ones.
  @JsonKey(includeIfNull: false)
  final String? iban;

  /// The company's own Peppol address (`0208:0403170701`). Empty: it follows from a Belgian VAT.
  /// number.
  @JsonKey(name: 'peppol_id')
  final String peppolId;

  /// Refuses to post a document that needs an electronic invoice and has problems.
  @JsonKey(name: 'required_to_post')
  final bool requiredToPost;

  /// When the settings were last saved; null while the defaults apply.
  @JsonKey(includeIfNull: false,name: 'updated_at')
  final DateTime? updatedAt;

  /// What a domestic line at 0 % is: `Z` (taxed at zero) or `E` (exempt). Null: not decided, and.
  /// such a line cannot be written.
  @JsonKey(includeIfNull: false,name: 'zero_vat_category')
  final String? zeroVatCategory;

  /// Why the lines are exempt, as the customer reads it. Needed for `E`.
  @JsonKey(name: 'zero_vat_reason')
  final String zeroVatReason;

  Map<String, Object?> toJson() => _$EinvoiceSettingsToJson(this);
}
