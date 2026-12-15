// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'document_template_info.g.dart';

/// One document template and whether the company has its own.
@JsonSerializable()
class DocumentTemplateInfo {
  const DocumentTemplateInfo({
    required this.custom,
    required this.name,
    this.updatedAt,
    this.updatedBy,
  });
  
  factory DocumentTemplateInfo.fromJson(Map<String, Object?> json) => _$DocumentTemplateInfoFromJson(json);
  
  /// Whether the company's documents are made with its own source instead of the shipped file.
  final bool custom;

  /// `quotation`, `order_confirmation`, ...: the name of the shipped file without `.typ`.
  final String name;

  /// When the company's own source was last changed, and by whom.
  @JsonKey(includeIfNull: false,name: 'updated_at')
  final DateTime? updatedAt;
  @JsonKey(includeIfNull: false,name: 'updated_by')
  final String? updatedBy;

  Map<String, Object?> toJson() => _$DocumentTemplateInfoToJson(this);
}
