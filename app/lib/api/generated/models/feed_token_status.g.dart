// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'feed_token_status.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

FeedTokenStatus _$FeedTokenStatusFromJson(Map<String, dynamic> json) =>
    FeedTokenStatus(
      active: json['active'] as bool,
      createdAt: json['created_at'] == null
          ? null
          : DateTime.parse(json['created_at'] as String),
      usedAt: json['used_at'] == null
          ? null
          : DateTime.parse(json['used_at'] as String),
    );

Map<String, dynamic> _$FeedTokenStatusToJson(FeedTokenStatus instance) =>
    <String, dynamic>{
      'active': instance.active,
      'created_at': ?instance.createdAt?.toIso8601String(),
      'used_at': ?instance.usedAt?.toIso8601String(),
    };
