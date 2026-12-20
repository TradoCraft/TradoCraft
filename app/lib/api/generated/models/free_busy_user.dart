// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'busy_block.dart';

part 'free_busy_user.g.dart';

@JsonSerializable()
class FreeBusyUser {
  const FreeBusyUser({
    required this.busy,
    required this.displayName,
    required this.userId,
  });
  
  factory FreeBusyUser.fromJson(Map<String, Object?> json) => _$FreeBusyUserFromJson(json);
  
  /// Merged: blocks that touch or overlap are one.
  final List<BusyBlock> busy;
  @JsonKey(name: 'display_name')
  final String displayName;
  @JsonKey(name: 'user_id')
  final String userId;

  Map<String, Object?> toJson() => _$FreeBusyUserToJson(this);
}
