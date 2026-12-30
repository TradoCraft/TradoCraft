// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'production_queue_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ProductionQueueInput _$ProductionQueueInputFromJson(
  Map<String, dynamic> json,
) => ProductionQueueInput(
  date: DateTime.parse(json['date'] as String),
  operationIds: (json['operation_ids'] as List<dynamic>)
      .map((e) => e as String)
      .toList(),
);

Map<String, dynamic> _$ProductionQueueInputToJson(
  ProductionQueueInput instance,
) => <String, dynamic>{
  'date': instance.date.toIso8601String(),
  'operation_ids': instance.operationIds,
};
