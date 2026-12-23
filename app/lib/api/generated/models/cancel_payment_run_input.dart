// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'cancel_payment_run_input.g.dart';

@JsonSerializable()
class CancelPaymentRunInput {
  const CancelPaymentRunInput({
    this.notUploaded,
  });
  
  factory CancelPaymentRunInput.fromJson(Map<String, Object?> json) => _$CancelPaymentRunInputFromJson(json);
  
  /// Required once the file was made: the file was not uploaded to the bank.
  @JsonKey(includeIfNull: false,name: 'not_uploaded')
  final bool? notUploaded;

  Map<String, Object?> toJson() => _$CancelPaymentRunInputToJson(this);
}
