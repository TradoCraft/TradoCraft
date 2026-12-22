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
    this.outsideHours,
  });
  
  factory FreeBusyUser.fromJson(Map<String, Object?> json) => _$FreeBusyUserFromJson(json);
  
  /// Merged: blocks that touch or overlap are one.
  final List<BusyBlock> busy;
  @JsonKey(name: 'display_name')
  final String displayName;

  /// The times of the window outside the person's working hours (the working hours of the.
  /// planning: their own, else the company's). Empty when no working hours are set.
  /// Not required, so that a client also reads the answer of a server from before working.
  /// hours, which leaves it out.
  @JsonKey(includeIfNull: false,name: 'outside_hours')
  final List<BusyBlock>? outsideHours;
  @JsonKey(name: 'user_id')
  final String userId;

  Map<String, Object?> toJson() => _$FreeBusyUserToJson(this);
}
