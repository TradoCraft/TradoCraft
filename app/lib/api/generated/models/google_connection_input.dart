// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'google_connection_input.g.dart';

@JsonSerializable()
class GoogleConnectionInput {
  const GoogleConnectionInput({
    required this.active,
    required this.clientEmail,
    required this.secretRef,
  });
  
  factory GoogleConnectionInput.fromJson(Map<String, Object?> json) => _$GoogleConnectionInputFromJson(json);
  
  final bool active;
  @JsonKey(name: 'client_email')
  final String clientEmail;
  @JsonKey(name: 'secret_ref')
  final String secretRef;

  Map<String, Object?> toJson() => _$GoogleConnectionInputToJson(this);
}
