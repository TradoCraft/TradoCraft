// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'access_key_info.dart';

part 'access_key_created.g.dart';

/// A new key. `key` is shown this once and cannot be read again.
@JsonSerializable()
class AccessKeyCreated {
  const AccessKeyCreated({
    required this.info,
    required this.key,
  });
  
  factory AccessKeyCreated.fromJson(Map<String, Object?> json) => _$AccessKeyCreatedFromJson(json);
  
  final AccessKeyInfo info;
  final String key;

  Map<String, Object?> toJson() => _$AccessKeyCreatedToJson(this);
}
