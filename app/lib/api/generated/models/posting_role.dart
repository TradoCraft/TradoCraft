// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'posting_role.g.dart';

@JsonSerializable()
class PostingRole {
  const PostingRole({
    required this.code,
    required this.description,
    required this.perProduct,
  });
  
  factory PostingRole.fromJson(Map<String, Object?> json) => _$PostingRoleFromJson(json);
  
  final String code;
  final String description;

  /// Whether a product family or a product can have its own account for this role.
  @JsonKey(name: 'per_product')
  final bool perProduct;

  Map<String, Object?> toJson() => _$PostingRoleToJson(this);
}
