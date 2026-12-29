// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'serial_count_posting.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

SerialCountPosting _$SerialCountPostingFromJson(Map<String, dynamic> json) =>
    SerialCountPosting(
      found: (json['found'] as List<dynamic>).map((e) => e as String).toList(),
      missing: (json['missing'] as List<dynamic>)
          .map((e) => MissingUnit.fromJson(e as Map<String, dynamic>))
          .toList(),
    );

Map<String, dynamic> _$SerialCountPostingToJson(SerialCountPosting instance) =>
    <String, dynamic>{'found': instance.found, 'missing': instance.missing};
