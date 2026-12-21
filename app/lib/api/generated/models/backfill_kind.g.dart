// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'backfill_kind.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

BackfillKind _$BackfillKindFromJson(Map<String, dynamic> json) => BackfillKind(
  documents: (json['documents'] as num).toInt(),
  entries: (json['entries'] as num).toInt(),
  sourceType: json['source_type'] as String,
);

Map<String, dynamic> _$BackfillKindToJson(BackfillKind instance) =>
    <String, dynamic>{
      'documents': instance.documents,
      'entries': instance.entries,
      'source_type': instance.sourceType,
    };
