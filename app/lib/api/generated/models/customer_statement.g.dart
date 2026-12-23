// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'customer_statement.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

CustomerStatement _$CustomerStatementFromJson(Map<String, dynamic> json) =>
    CustomerStatement(
      currencies: (json['currencies'] as List<dynamic>)
          .map((e) => StatementCurrency.fromJson(e as Map<String, dynamic>))
          .toList(),
      customerId: json['customer_id'] as String,
      customerName: json['customer_name'] as String,
      day: DateTime.parse(json['day'] as String),
      language: json['language'] as String,
      email: json['email'] as String?,
    );

Map<String, dynamic> _$CustomerStatementToJson(CustomerStatement instance) =>
    <String, dynamic>{
      'currencies': instance.currencies,
      'customer_id': instance.customerId,
      'customer_name': instance.customerName,
      'day': instance.day.toIso8601String(),
      'email': ?instance.email,
      'language': instance.language,
    };
