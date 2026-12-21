// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'reverse_entry_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ReverseEntryInput _$ReverseEntryInputFromJson(Map<String, dynamic> json) =>
    ReverseEntryInput(
      date: json['date'] == null
          ? null
          : DateTime.parse(json['date'] as String),
      memo: json['memo'] as String?,
    );

Map<String, dynamic> _$ReverseEntryInputToJson(ReverseEntryInput instance) =>
    <String, dynamic>{
      'date': ?instance.date?.toIso8601String(),
      'memo': ?instance.memo,
    };
