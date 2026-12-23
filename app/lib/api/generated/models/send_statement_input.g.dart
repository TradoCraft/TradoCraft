// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'send_statement_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

SendStatementInput _$SendStatementInputFromJson(Map<String, dynamic> json) =>
    SendStatementInput(
      day: json['day'] == null ? null : DateTime.parse(json['day'] as String),
      to: json['to'] as String?,
    );

Map<String, dynamic> _$SendStatementInputToJson(SendStatementInput instance) =>
    <String, dynamic>{
      'day': ?instance.day?.toIso8601String(),
      'to': ?instance.to,
    };
