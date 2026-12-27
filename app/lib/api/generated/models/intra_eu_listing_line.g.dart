// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'intra_eu_listing_line.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

IntraEuListingLine _$IntraEuListingLineFromJson(Map<String, dynamic> json) =>
    IntraEuListingLine(
      amount: json['amount'] as String,
      code: json['code'] as String,
      customerId: json['customer_id'] as String,
      name: json['name'] as String,
      vatNumber: json['vat_number'] as String,
      corrects: json['corrects'] as String?,
    );

Map<String, dynamic> _$IntraEuListingLineToJson(IntraEuListingLine instance) =>
    <String, dynamic>{
      'amount': instance.amount,
      'code': instance.code,
      'corrects': ?instance.corrects,
      'customer_id': instance.customerId,
      'name': instance.name,
      'vat_number': instance.vatNumber,
    };
