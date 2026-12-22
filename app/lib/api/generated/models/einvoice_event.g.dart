// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'einvoice_event.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

EinvoiceEvent _$EinvoiceEventFromJson(Map<String, dynamic> json) =>
    EinvoiceEvent(
      createdAt: DateTime.parse(json['created_at'] as String),
      message: json['message'] as String,
      status: json['status'] as String,
      userName: json['user_name'] as String?,
    );

Map<String, dynamic> _$EinvoiceEventToJson(EinvoiceEvent instance) =>
    <String, dynamic>{
      'created_at': instance.createdAt.toIso8601String(),
      'message': instance.message,
      'status': instance.status,
      'user_name': ?instance.userName,
    };
