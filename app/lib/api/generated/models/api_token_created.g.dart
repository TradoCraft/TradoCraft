// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'api_token_created.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ApiTokenCreated _$ApiTokenCreatedFromJson(Map<String, dynamic> json) =>
    ApiTokenCreated(
      info: ApiTokenInfo.fromJson(json['info'] as Map<String, dynamic>),
      token: json['token'] as String,
    );

Map<String, dynamic> _$ApiTokenCreatedToJson(ApiTokenCreated instance) =>
    <String, dynamic>{'info': instance.info, 'token': instance.token};
