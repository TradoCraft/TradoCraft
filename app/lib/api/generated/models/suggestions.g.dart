// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'suggestions.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

Suggestions _$SuggestionsFromJson(Map<String, dynamic> json) => Suggestions(
  slots: (json['slots'] as List<dynamic>)
      .map((e) => BusyBlock.fromJson(e as Map<String, dynamic>))
      .toList(),
);

Map<String, dynamic> _$SuggestionsToJson(Suggestions instance) =>
    <String, dynamic>{'slots': instance.slots};
