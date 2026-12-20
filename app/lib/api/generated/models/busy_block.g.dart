// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'busy_block.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

BusyBlock _$BusyBlockFromJson(Map<String, dynamic> json) => BusyBlock(
  endsAt: DateTime.parse(json['ends_at'] as String),
  startsAt: DateTime.parse(json['starts_at'] as String),
);

Map<String, dynamic> _$BusyBlockToJson(BusyBlock instance) => <String, dynamic>{
  'ends_at': instance.endsAt.toIso8601String(),
  'starts_at': instance.startsAt.toIso8601String(),
};
