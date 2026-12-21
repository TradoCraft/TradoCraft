// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'google_connection_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

GoogleConnectionInput _$GoogleConnectionInputFromJson(
  Map<String, dynamic> json,
) => GoogleConnectionInput(
  active: json['active'] as bool,
  clientEmail: json['client_email'] as String,
  secretRef: json['secret_ref'] as String,
);

Map<String, dynamic> _$GoogleConnectionInputToJson(
  GoogleConnectionInput instance,
) => <String, dynamic>{
  'active': instance.active,
  'client_email': instance.clientEmail,
  'secret_ref': instance.secretRef,
};
