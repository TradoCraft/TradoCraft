// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'family_member.dart';

part 'column_family.g.dart';

/// The keys a keyed column family ([`Column::per_key`]) has for the caller's company.
@JsonSerializable()
class ColumnFamily {
  const ColumnFamily({
    required this.members,
    required this.prefix,
  });
  
  factory ColumnFamily.fromJson(Map<String, Object?> json) => _$ColumnFamilyFromJson(json);
  
  final List<FamilyMember> members;
  final String prefix;

  Map<String, Object?> toJson() => _$ColumnFamilyToJson(this);
}
