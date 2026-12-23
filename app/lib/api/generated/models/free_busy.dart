// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'free_busy_resource.dart';
import 'free_busy_user.dart';

part 'free_busy.g.dart';

@JsonSerializable()
class FreeBusy {
  const FreeBusy({
    required this.from,
    required this.to,
    required this.users,
    this.resources,
  });
  
  factory FreeBusy.fromJson(Map<String, Object?> json) => _$FreeBusyFromJson(json);
  
  final DateTime from;

  /// The resources asked for, in the order of their names. Not required, so that a client.
  /// also reads the answer of a server from before resources, which leaves it out.
  @JsonKey(includeIfNull: false)
  final List<FreeBusyResource>? resources;
  final DateTime to;
  final List<FreeBusyUser> users;

  Map<String, Object?> toJson() => _$FreeBusyToJson(this);
}
