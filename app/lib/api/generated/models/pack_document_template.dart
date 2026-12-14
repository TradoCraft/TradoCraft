// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'pack_document_template.g.dart';

/// A company's own source for a document template (ADR 0116), as a pack states it.
@JsonSerializable()
class PackDocumentTemplate {
  const PackDocumentTemplate({
    required this.lines,
    required this.name,
  });
  
  factory PackDocumentTemplate.fromJson(Map<String, Object?> json) => _$PackDocumentTemplateFromJson(json);
  
  /// The Typst source, one entry per line, so that a change shows as changed lines in a.
  /// repository. The lines are joined with a line feed.
  final List<String> lines;

  /// The template it replaces: `quotation`, `order_confirmation`, `delivery_note`, ...
  final String name;

  Map<String, Object?> toJson() => _$PackDocumentTemplateToJson(this);
}
