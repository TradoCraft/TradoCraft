// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'family_member.g.dart';

/// One key of a keyed column family, as a mapping screen offers it.
@JsonSerializable()
class FamilyMember {
  const FamilyMember({
    required this.hint,
    required this.key,
    required this.label,
  });
  
  factory FamilyMember.fromJson(Map<String, Object?> json) => _$FamilyMemberFromJson(json);
  
  /// How a cell is written, e.g. `number`, `text`, `true/false`, `min..max`, or the options of.
  /// a choice.
  final String hint;

  /// The key: the column is `<prefix>_<key>`.
  final String key;

  /// What a person calls it.
  final String label;

  Map<String, Object?> toJson() => _$FamilyMemberToJson(this);
}
