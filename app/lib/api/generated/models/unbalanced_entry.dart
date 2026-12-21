// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'unbalanced_entry.g.dart';

@JsonSerializable()
class UnbalancedEntry {
  const UnbalancedEntry({
    required this.credit,
    required this.debit,
    required this.id,
    this.number,
  });
  
  factory UnbalancedEntry.fromJson(Map<String, Object?> json) => _$UnbalancedEntryFromJson(json);
  
  final String credit;
  final String debit;
  final String id;
  @JsonKey(includeIfNull: false)
  final String? number;

  Map<String, Object?> toJson() => _$UnbalancedEntryToJson(this);
}
