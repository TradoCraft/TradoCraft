// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'scan_result.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ScanResult _$ScanResultFromJson(Map<String, dynamic> json) => ScanResult(
  code: json['code'] as String,
  matches: (json['matches'] as List<dynamic>)
      .map((e) => ScanMatch.fromJson(e as Map<String, dynamic>))
      .toList(),
  gs1: json['gs1'] == null
      ? null
      : Gs1Data.fromJson(json['gs1'] as Map<String, dynamic>),
  problem: json['problem'] as String?,
);

Map<String, dynamic> _$ScanResultToJson(ScanResult instance) =>
    <String, dynamic>{
      'code': instance.code,
      'gs1': ?instance.gs1,
      'matches': instance.matches,
      'problem': ?instance.problem,
    };
