// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'backfill_blocked.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

BackfillBlocked _$BackfillBlockedFromJson(Map<String, dynamic> json) =>
    BackfillBlocked(
      blockedBy: json['blocked_by'] as String,
      id: json['id'] as String,
      label: json['label'] as String,
      sourceType: json['source_type'] as String,
    );

Map<String, dynamic> _$BackfillBlockedToJson(BackfillBlocked instance) =>
    <String, dynamic>{
      'blocked_by': instance.blockedBy,
      'id': instance.id,
      'label': instance.label,
      'source_type': instance.sourceType,
    };
