// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'microsoft_connection_input.g.dart';

@JsonSerializable()
class MicrosoftConnectionInput {
  const MicrosoftConnectionInput({
    required this.active,
    required this.clientId,
    required this.secretRef,
    required this.tenantId,
  });
  
  factory MicrosoftConnectionInput.fromJson(Map<String, Object?> json) => _$MicrosoftConnectionInputFromJson(json);
  
  final bool active;
  @JsonKey(name: 'client_id')
  final String clientId;
  @JsonKey(name: 'secret_ref')
  final String secretRef;
  @JsonKey(name: 'tenant_id')
  final String tenantId;

  Map<String, Object?> toJson() => _$MicrosoftConnectionInputToJson(this);
}
