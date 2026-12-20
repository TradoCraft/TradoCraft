// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'directory_team.g.dart';

@JsonSerializable()
class DirectoryTeam {
  const DirectoryTeam({
    required this.id,
    required this.memberIds,
    required this.name,
  });
  
  factory DirectoryTeam.fromJson(Map<String, Object?> json) => _$DirectoryTeamFromJson(json);
  
  final String id;
  @JsonKey(name: 'member_ids')
  final List<String> memberIds;
  final String name;

  Map<String, Object?> toJson() => _$DirectoryTeamToJson(this);
}
