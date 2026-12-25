// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'pick_candidate.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

PickCandidate _$PickCandidateFromJson(Map<String, dynamic> json) =>
    PickCandidate(
      carrier: json['carrier'] as String,
      customerName: json['customer_name'] as String,
      deliveryNoteId: json['delivery_note_id'] as String,
      deliveryNoteNumber: json['delivery_note_number'] as String,
      lineCount: (json['line_count'] as num).toInt(),
      orderNumber: json['order_number'] as String,
      warehouses: (json['warehouses'] as List<dynamic>)
          .map((e) => e as String)
          .toList(),
      zones: (json['zones'] as List<dynamic>).map((e) => e as String).toList(),
      plannedDate: json['planned_date'] == null
          ? null
          : DateTime.parse(json['planned_date'] as String),
    );

Map<String, dynamic> _$PickCandidateToJson(PickCandidate instance) =>
    <String, dynamic>{
      'carrier': instance.carrier,
      'customer_name': instance.customerName,
      'delivery_note_id': instance.deliveryNoteId,
      'delivery_note_number': instance.deliveryNoteNumber,
      'line_count': instance.lineCount,
      'order_number': instance.orderNumber,
      'planned_date': ?instance.plannedDate?.toIso8601String(),
      'warehouses': instance.warehouses,
      'zones': instance.zones,
    };
