// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'writing_tool.dart';

part 'writing_settings.g.dart';

@JsonSerializable()
class WritingSettings {
  const WritingSettings({
    required this.proofreading,
    required this.proofreadingLanguages,
    required this.tools,
    this.proofreadingLanguage,
  });
  
  factory WritingSettings.fromJson(Map<String, Object?> json) => _$WritingSettingsFromJson(json);
  
  final bool proofreading;

  /// Deprecated: set only when exactly one language is supported. Use `proofreading_languages`.
  @JsonKey(includeIfNull: false,name: 'proofreading_language')
  final String? proofreadingLanguage;

  /// Languages the deployment can check; empty means every language (LanguageTool is set up).
  @JsonKey(name: 'proofreading_languages')
  final List<String> proofreadingLanguages;
  final List<WritingTool> tools;

  Map<String, Object?> toJson() => _$WritingSettingsToJson(this);
}
