// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'send_statement_input.g.dart';

@JsonSerializable()
class SendStatementInput {
  const SendStatementInput({
    this.day,
    this.to,
  });
  
  factory SendStatementInput.fromJson(Map<String, Object?> json) => _$SendStatementInputFromJson(json);
  
  /// The day at whose end is counted; today when left out.
  @JsonKey(includeIfNull: false)
  final DateTime? day;

  /// Where to send it; the customer's own address when left out.
  @JsonKey(includeIfNull: false)
  final String? to;

  Map<String, Object?> toJson() => _$SendStatementInputToJson(this);
}
