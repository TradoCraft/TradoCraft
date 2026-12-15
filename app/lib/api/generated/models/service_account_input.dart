// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'service_account_input.g.dart';

@JsonSerializable()
class ServiceAccountInput {
  const ServiceAccountInput({
    required this.name,
    required this.roles,
    this.active,
  });
  
  factory ServiceAccountInput.fromJson(Map<String, Object?> json) => _$ServiceAccountInputFromJson(json);
  
  @JsonKey(includeIfNull: false)
  final bool? active;
  final String name;

  /// Roles as for a person. Whatever they are, the account cannot administer users or sign-in.
  final List<String> roles;

  Map<String, Object?> toJson() => _$ServiceAccountInputToJson(this);
}
