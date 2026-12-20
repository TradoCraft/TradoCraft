// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'directory_team.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

DirectoryTeam _$DirectoryTeamFromJson(Map<String, dynamic> json) =>
    DirectoryTeam(
      id: json['id'] as String,
      memberIds: (json['member_ids'] as List<dynamic>)
          .map((e) => e as String)
          .toList(),
      name: json['name'] as String,
    );

Map<String, dynamic> _$DirectoryTeamToJson(DirectoryTeam instance) =>
    <String, dynamic>{
      'id': instance.id,
      'member_ids': instance.memberIds,
      'name': instance.name,
    };
