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
    required this.tools,
    this.proofreadingLanguage,
  });
  
  factory WritingSettings.fromJson(Map<String, Object?> json) => _$WritingSettingsFromJson(json);
  
  final bool proofreading;
  @JsonKey(includeIfNull: false,name: 'proofreading_language')
  final String? proofreadingLanguage;
  final List<WritingTool> tools;

  Map<String, Object?> toJson() => _$WritingSettingsToJson(this);
}
