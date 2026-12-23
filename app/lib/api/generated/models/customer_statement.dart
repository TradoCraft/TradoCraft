// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'statement_currency.dart';

part 'customer_statement.g.dart';

@JsonSerializable()
class CustomerStatement {
  const CustomerStatement({
    required this.currencies,
    required this.customerId,
    required this.customerName,
    required this.day,
    required this.language,
    this.email,
  });
  
  factory CustomerStatement.fromJson(Map<String, Object?> json) => _$CustomerStatementFromJson(json);
  
  /// The company currency first.
  final List<StatementCurrency> currencies;
  @JsonKey(name: 'customer_id')
  final String customerId;
  @JsonKey(name: 'customer_name')
  final String customerName;
  final DateTime day;

  /// The address it is sent to by default.
  @JsonKey(includeIfNull: false)
  final String? email;
  final String language;

  Map<String, Object?> toJson() => _$CustomerStatementToJson(this);
}
