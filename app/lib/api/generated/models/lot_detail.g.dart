// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'lot_detail.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

LotDetail _$LotDetailFromJson(Map<String, dynamic> json) => LotDetail(
  history: (json['history'] as List<dynamic>)
      .map((e) => LotStatusChange.fromJson(e as Map<String, dynamic>))
      .toList(),
  lot: Lot.fromJson(json['lot'] as Map<String, dynamic>),
);

Map<String, dynamic> _$LotDetailToJson(LotDetail instance) => <String, dynamic>{
  'history': instance.history,
  'lot': instance.lot,
};
