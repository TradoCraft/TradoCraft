// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'import_input.g.dart';

@JsonSerializable()
class ImportInput {
  const ImportInput({
    required this.contentBase64,
    this.fileName,
  });
  
  factory ImportInput.fromJson(Map<String, Object?> json) => _$ImportInputFromJson(json);
  
  /// The file, base64-encoded: a CAMT.053 XML file or a CODA file.
  @JsonKey(name: 'content_base64')
  final String contentBase64;
  @JsonKey(includeIfNull: false,name: 'file_name')
  final String? fileName;

  Map<String, Object?> toJson() => _$ImportInputToJson(this);
}
