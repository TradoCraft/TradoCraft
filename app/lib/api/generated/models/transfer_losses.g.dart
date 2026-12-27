// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'transfer_losses.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

TransferLosses _$TransferLossesFromJson(Map<String, dynamic> json) =>
    TransferLosses(
      entries: (json['entries'] as List<dynamic>)
          .map((e) => TransferLoss.fromJson(e as Map<String, dynamic>))
          .toList(),
      note: json['note'] as String,
    );

Map<String, dynamic> _$TransferLossesToJson(TransferLosses instance) =>
    <String, dynamic>{'entries': instance.entries, 'note': instance.note};
