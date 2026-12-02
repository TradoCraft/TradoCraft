// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'writing_settings.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

WritingSettings _$WritingSettingsFromJson(Map<String, dynamic> json) =>
    WritingSettings(
      proofreading: json['proofreading'] as bool,
      proofreadingLanguages: (json['proofreading_languages'] as List<dynamic>)
          .map((e) => e as String)
          .toList(),
      tools: (json['tools'] as List<dynamic>)
          .map((e) => WritingTool.fromJson(e as Map<String, dynamic>))
          .toList(),
      proofreadingLanguage: json['proofreading_language'] as String?,
    );

Map<String, dynamic> _$WritingSettingsToJson(WritingSettings instance) =>
    <String, dynamic>{
      'proofreading': instance.proofreading,
      'proofreading_language': ?instance.proofreadingLanguage,
      'proofreading_languages': instance.proofreadingLanguages,
      'tools': instance.tools,
    };
