// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'access_key_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AccessKeyInput _$AccessKeyInputFromJson(Map<String, dynamic> json) =>
    AccessKeyInput(
      expiresInDays: (json['expires_in_days'] as num?)?.toInt(),
      label: json['label'] as String?,
    );

Map<String, dynamic> _$AccessKeyInputToJson(AccessKeyInput instance) =>
    <String, dynamic>{
      'expires_in_days': ?instance.expiresInDays,
      'label': ?instance.label,
    };
