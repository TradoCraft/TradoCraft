// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'access_key_info.dart';

part 'service_account.g.dart';

/// A service account of the active company.
@JsonSerializable()
class ServiceAccount {
  const ServiceAccount({
    required this.active,
    required this.createdAt,
    required this.id,
    required this.keys,
    required this.name,
    required this.roles,
  });
  
  factory ServiceAccount.fromJson(Map<String, Object?> json) => _$ServiceAccountFromJson(json);
  
  /// A deactivated account keeps its keys, but none of them signs in.
  final bool active;
  @JsonKey(name: 'created_at')
  final DateTime createdAt;
  final String id;

  /// Newest first, revoked and expired ones included.
  final List<AccessKeyInfo> keys;
  final String name;
  final List<String> roles;

  Map<String, Object?> toJson() => _$ServiceAccountToJson(this);
}
