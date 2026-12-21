// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'journal_entry_summary.dart';

part 'entry_list.g.dart';

@JsonSerializable()
class EntryList {
  const EntryList({
    required this.items,
    required this.total,
  });
  
  factory EntryList.fromJson(Map<String, Object?> json) => _$EntryListFromJson(json);
  
  final List<JournalEntrySummary> items;
  final int total;

  Map<String, Object?> toJson() => _$EntryListToJson(this);
}
