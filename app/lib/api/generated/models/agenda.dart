// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'agenda_item.dart';
import 'agenda_user.dart';

part 'agenda.g.dart';

@JsonSerializable()
class Agenda {
  const Agenda({
    required this.from,
    required this.items,
    required this.to,
    required this.truncated,
    required this.users,
  });
  
  factory Agenda.fromJson(Map<String, Object?> json) => _$AgendaFromJson(json);
  
  final DateTime from;

  /// Ordered by start.
  final List<AgendaItem> items;
  final DateTime to;

  /// More items exist than were returned: narrow the window or the people.
  final bool truncated;
  final List<AgendaUser> users;

  Map<String, Object?> toJson() => _$AgendaToJson(this);
}
