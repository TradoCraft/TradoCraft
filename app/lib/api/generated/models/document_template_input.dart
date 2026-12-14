// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'document_template_input.g.dart';

@JsonSerializable()
class DocumentTemplateInput {
  const DocumentTemplateInput({
    required this.source,
  });
  
  factory DocumentTemplateInput.fromJson(Map<String, Object?> json) => _$DocumentTemplateInputFromJson(json);
  
  /// Typst source, at most 256 KiB.
  final String source;

  Map<String, Object?> toJson() => _$DocumentTemplateInputToJson(this);
}
