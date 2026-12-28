// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'transfer_arrivals.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

TransferArrivals _$TransferArrivalsFromJson(Map<String, dynamic> json) =>
    TransferArrivals(
      entries: (json['entries'] as List<dynamic>)
          .map((e) => TransferArrival.fromJson(e as Map<String, dynamic>))
          .toList(),
    );

Map<String, dynamic> _$TransferArrivalsToJson(TransferArrivals instance) =>
    <String, dynamic>{'entries': instance.entries};
