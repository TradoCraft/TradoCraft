// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'remove_run_payment_input.g.dart';

@JsonSerializable()
class RemoveRunPaymentInput {
  const RemoveRunPaymentInput({
    this.bankRejected,
  });
  
  factory RemoveRunPaymentInput.fromJson(Map<String, Object?> json) => _$RemoveRunPaymentInputFromJson(json);
  
  /// Required once the file was made: the bank rejected the transfer.
  @JsonKey(includeIfNull: false,name: 'bank_rejected')
  final bool? bankRejected;

  Map<String, Object?> toJson() => _$RemoveRunPaymentInputToJson(this);
}
