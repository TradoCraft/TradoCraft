// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'api_token_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ApiTokenInput _$ApiTokenInputFromJson(Map<String, dynamic> json) =>
    ApiTokenInput(
      expiresInDays: (json['expires_in_days'] as num?)?.toInt(),
      label: json['label'] as String?,
    );

Map<String, dynamic> _$ApiTokenInputToJson(ApiTokenInput instance) =>
    <String, dynamic>{
      'expires_in_days': ?instance.expiresInDays,
      'label': ?instance.label,
    };
