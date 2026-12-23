// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'aged_partner.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

AgedPartner _$AgedPartnerFromJson(Map<String, dynamic> json) => AgedPartner(
  notDue: json['not_due'] as String,
  overdue: (json['overdue'] as List<dynamic>).map((e) => e as String).toList(),
  total: json['total'] as String,
  partnerId: json['partner_id'] as String?,
  partnerName: json['partner_name'] as String?,
  partnerType: json['partner_type'] as String?,
);

Map<String, dynamic> _$AgedPartnerToJson(AgedPartner instance) =>
    <String, dynamic>{
      'not_due': instance.notDue,
      'overdue': instance.overdue,
      'partner_id': ?instance.partnerId,
      'partner_name': ?instance.partnerName,
      'partner_type': ?instance.partnerType,
      'total': instance.total,
    };
