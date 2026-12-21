// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'google_connection.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

GoogleConnection _$GoogleConnectionFromJson(Map<String, dynamic> json) =>
    GoogleConnection(
      active: json['active'] as bool,
      clientEmail: json['client_email'] as String,
      secretRef: json['secret_ref'] as String,
      updatedAt: DateTime.parse(json['updated_at'] as String),
      lastError: json['last_error'] as String?,
      lastOkAt: json['last_ok_at'] == null
          ? null
          : DateTime.parse(json['last_ok_at'] as String),
    );

Map<String, dynamic> _$GoogleConnectionToJson(GoogleConnection instance) =>
    <String, dynamic>{
      'active': instance.active,
      'client_email': instance.clientEmail,
      'last_error': ?instance.lastError,
      'last_ok_at': ?instance.lastOkAt?.toIso8601String(),
      'secret_ref': instance.secretRef,
      'updated_at': instance.updatedAt.toIso8601String(),
    };
