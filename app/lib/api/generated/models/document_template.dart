// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'document_template.g.dart';

/// A document template with the source the company's documents are made with.
@JsonSerializable()
class DocumentTemplate {
  const DocumentTemplate({
    required this.custom,
    required this.name,
    required this.source,
  });
  
  factory DocumentTemplate.fromJson(Map<String, Object?> json) => _$DocumentTemplateFromJson(json);
  
  final bool custom;
  final String name;

  /// Typst source: the company's own, or the shipped file.
  final String source;

  Map<String, Object?> toJson() => _$DocumentTemplateToJson(this);
}
