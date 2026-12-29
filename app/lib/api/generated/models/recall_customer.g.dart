// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'recall_customer.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

RecallCustomer _$RecallCustomerFromJson(Map<String, dynamic> json) =>
    RecallCustomer(
      customerId: json['customer_id'] as String,
      customerName: json['customer_name'] as String,
      fromTrace: json['from_trace'] as bool,
      goods: (json['goods'] as List<dynamic>)
          .map((e) => ReceivedGoods.fromJson(e as Map<String, dynamic>))
          .toList(),
      note: json['note'] as String,
      handledAt: json['handled_at'] == null
          ? null
          : DateTime.parse(json['handled_at'] as String),
      handledByName: json['handled_by_name'] as String?,
      mail: json['mail'] as String?,
      mailError: json['mail_error'] as String?,
      mailedAt: json['mailed_at'] == null
          ? null
          : DateTime.parse(json['mailed_at'] as String),
    );

Map<String, dynamic> _$RecallCustomerToJson(RecallCustomer instance) =>
    <String, dynamic>{
      'customer_id': instance.customerId,
      'customer_name': instance.customerName,
      'from_trace': instance.fromTrace,
      'goods': instance.goods,
      'handled_at': ?instance.handledAt?.toIso8601String(),
      'handled_by_name': ?instance.handledByName,
      'mail': ?instance.mail,
      'mail_error': ?instance.mailError,
      'mailed_at': ?instance.mailedAt?.toIso8601String(),
      'note': instance.note,
    };
