// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'reconcile_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ReconcileInput _$ReconcileInputFromJson(Map<String, dynamic> json) =>
    ReconcileInput(
      lineIds: (json['line_ids'] as List<dynamic>)
          .map((e) => e as String)
          .toList(),
    );

Map<String, dynamic> _$ReconcileInputToJson(ReconcileInput instance) =>
    <String, dynamic>{'line_ids': instance.lineIds};
