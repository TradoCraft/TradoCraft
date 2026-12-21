// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'feed_token_created.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

FeedTokenCreated _$FeedTokenCreatedFromJson(Map<String, dynamic> json) =>
    FeedTokenCreated(
      createdAt: DateTime.parse(json['created_at'] as String),
      path: json['path'] as String,
      token: json['token'] as String,
    );

Map<String, dynamic> _$FeedTokenCreatedToJson(FeedTokenCreated instance) =>
    <String, dynamic>{
      'created_at': instance.createdAt.toIso8601String(),
      'path': instance.path,
      'token': instance.token,
    };
