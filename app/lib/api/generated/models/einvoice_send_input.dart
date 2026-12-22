// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'einvoice_send_input.g.dart';

@JsonSerializable()
class EinvoiceSendInput {
  const EinvoiceSendInput({
    required this.recipientId,
  });
  
  factory EinvoiceSendInput.fromJson(Map<String, Object?> json) => _$EinvoiceSendInputFromJson(json);
  
  /// The Peppol address the person saw. The invoice is not sent to another one.
  @JsonKey(name: 'recipient_id')
  final String recipientId;

  Map<String, Object?> toJson() => _$EinvoiceSendInputToJson(this);
}
