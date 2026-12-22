// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'backfill_report.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

BackfillReport _$BackfillReportFromJson(Map<String, dynamic> json) =>
    BackfillReport(
      dryRun: json['dry_run'] as bool,
      entries: (json['entries'] as num).toInt(),
      kinds: (json['kinds'] as List<dynamic>)
          .map((e) => BackfillKind.fromJson(e as Map<String, dynamic>))
          .toList(),
    );

Map<String, dynamic> _$BackfillReportToJson(BackfillReport instance) =>
    <String, dynamic>{
      'dry_run': instance.dryRun,
      'entries': instance.entries,
      'kinds': instance.kinds,
    };
