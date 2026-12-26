// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'client_listing_line.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

ClientListingLine _$ClientListingLineFromJson(Map<String, dynamic> json) =>
    ClientListingLine(
      customerId: json['customer_id'] as String,
      name: json['name'] as String,
      turnover: json['turnover'] as String,
      vat: json['vat'] as String,
      vatNumber: json['vat_number'] as String,
    );

Map<String, dynamic> _$ClientListingLineToJson(ClientListingLine instance) =>
    <String, dynamic>{
      'customer_id': instance.customerId,
      'name': instance.name,
      'turnover': instance.turnover,
      'vat': instance.vat,
      'vat_number': instance.vatNumber,
    };
