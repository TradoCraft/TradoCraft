// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'recall_customer_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

RecallCustomerInput _$RecallCustomerInputFromJson(Map<String, dynamic> json) =>
    RecallCustomerInput(
      customerId: json['customer_id'] as String,
      note: json['note'] as String?,
    );

Map<String, dynamic> _$RecallCustomerInputToJson(
  RecallCustomerInput instance,
) => <String, dynamic>{
  'customer_id': instance.customerId,
  'note': ?instance.note,
};
