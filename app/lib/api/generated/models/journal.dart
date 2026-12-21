// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'journal.g.dart';

@JsonSerializable()
class Journal {
  const Journal({
    required this.active,
    required this.code,
    required this.id,
    required this.kind,
    required this.name,
    required this.version,
    this.defaultAccountId,
  });
  
  factory Journal.fromJson(Map<String, Object?> json) => _$JournalFromJson(json);
  
  final bool active;

  /// Upper-case letters, digits, - and _; at most 10. Fixed once created.
  final String code;

  /// The account a bank or cash journal books against.
  @JsonKey(includeIfNull: false,name: 'default_account_id')
  final String? defaultAccountId;
  final String id;

  /// sales | purchase | bank | cash | stock | general | opening | closing
  final String kind;
  final String name;
  final int version;

  Map<String, Object?> toJson() => _$JournalToJson(this);
}
