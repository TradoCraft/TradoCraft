// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'einvoice_connection_input.g.dart';

@JsonSerializable()
class EinvoiceConnectionInput {
  const EinvoiceConnectionInput({
    required this.providerCompanyId,
    required this.secretRef,
    this.active,
    this.autoSend,
    this.testAccount,
  });
  
  factory EinvoiceConnectionInput.fromJson(Map<String, Object?> json) => _$EinvoiceConnectionInputFromJson(json);
  
  @JsonKey(includeIfNull: false)
  final bool? active;
  @JsonKey(includeIfNull: false,name: 'auto_send')
  final bool? autoSend;
  @JsonKey(name: 'provider_company_id')
  final String providerCompanyId;
  @JsonKey(name: 'secret_ref')
  final String secretRef;
  @JsonKey(includeIfNull: false,name: 'test_account')
  final bool? testAccount;

  Map<String, Object?> toJson() => _$EinvoiceConnectionInputToJson(this);
}
