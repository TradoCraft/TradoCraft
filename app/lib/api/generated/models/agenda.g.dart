// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'agenda.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

Agenda _$AgendaFromJson(Map<String, dynamic> json) => Agenda(
  from: DateTime.parse(json['from'] as String),
  items: (json['items'] as List<dynamic>)
      .map((e) => AgendaItem.fromJson(e as Map<String, dynamic>))
      .toList(),
  to: DateTime.parse(json['to'] as String),
  truncated: json['truncated'] as bool,
  users: (json['users'] as List<dynamic>)
      .map((e) => AgendaUser.fromJson(e as Map<String, dynamic>))
      .toList(),
);

Map<String, dynamic> _$AgendaToJson(Agenda instance) => <String, dynamic>{
  'from': instance.from.toIso8601String(),
  'items': instance.items,
  'to': instance.to.toIso8601String(),
  'truncated': instance.truncated,
  'users': instance.users,
};
