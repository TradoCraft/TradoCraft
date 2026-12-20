// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'free_busy_user.dart';

part 'free_busy.g.dart';

@JsonSerializable()
class FreeBusy {
  const FreeBusy({
    required this.from,
    required this.to,
    required this.users,
  });
  
  factory FreeBusy.fromJson(Map<String, Object?> json) => _$FreeBusyFromJson(json);
  
  final DateTime from;
  final DateTime to;
  final List<FreeBusyUser> users;

  Map<String, Object?> toJson() => _$FreeBusyToJson(this);
}
