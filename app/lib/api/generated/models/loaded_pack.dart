// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'loaded_pack.g.dart';

/// A pack as it was last loaded into the company.
@JsonSerializable()
class LoadedPack {
  const LoadedPack({
    required this.code,
    required this.created,
    required this.id,
    required this.loadedAt,
    required this.name,
    required this.unchanged,
    required this.updated,
    required this.version,
    this.loadedBy,
  });
  
  factory LoadedPack.fromJson(Map<String, Object?> json) => _$LoadedPackFromJson(json);
  
  final String code;

  /// Items the last load created, updated and left unchanged.
  final int created;
  final String id;
  @JsonKey(name: 'loaded_at')
  final DateTime loadedAt;
  @JsonKey(includeIfNull: false,name: 'loaded_by')
  final String? loadedBy;
  final String name;
  final int unchanged;
  final int updated;
  final String version;

  Map<String, Object?> toJson() => _$LoadedPackToJson(this);
}
