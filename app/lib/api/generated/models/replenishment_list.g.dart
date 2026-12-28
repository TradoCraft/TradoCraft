// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'replenishment_list.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ReplenishmentList _$ReplenishmentListFromJson(Map<String, dynamic> json) =>
    ReplenishmentList(
      hasLevels: json['has_levels'] as bool,
      lines: (json['lines'] as List<dynamic>)
          .map((e) => ReplenishmentLine.fromJson(e as Map<String, dynamic>))
          .toList(),
      warehouseId: json['warehouse_id'] as String,
    );

Map<String, dynamic> _$ReplenishmentListToJson(ReplenishmentList instance) =>
    <String, dynamic>{
      'has_levels': instance.hasLevels,
      'lines': instance.lines,
      'warehouse_id': instance.warehouseId,
    };
