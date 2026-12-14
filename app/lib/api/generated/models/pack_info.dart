// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'pack_info.g.dart';

/// What a pack is called. `code` identifies it across versions.
@JsonSerializable()
class PackInfo {
  const PackInfo({
    required this.code,
    required this.name,
    required this.version,
  });
  
  factory PackInfo.fromJson(Map<String, Object?> json) => _$PackInfoFromJson(json);
  
  /// Lowercase letters, digits, `.`, `_` and `-`; starts with a letter or digit.
  final String code;
  final String name;

  /// Free text, e.g. `2027.03` or a commit id.
  final String version;

  Map<String, Object?> toJson() => _$PackInfoToJson(this);
}
