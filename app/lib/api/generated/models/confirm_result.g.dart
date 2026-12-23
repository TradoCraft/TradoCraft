// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'confirm_result.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ConfirmResult _$ConfirmResultFromJson(Map<String, dynamic> json) =>
    ConfirmResult(
      booked: (json['booked'] as num).toInt(),
      warnings: (json['warnings'] as List<dynamic>)
          .map((e) => e as String)
          .toList(),
    );

Map<String, dynamic> _$ConfirmResultToJson(ConfirmResult instance) =>
    <String, dynamic>{'booked': instance.booked, 'warnings': instance.warnings};
