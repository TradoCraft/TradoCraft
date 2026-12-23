// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'sent_statement.g.dart';

@JsonSerializable()
class SentStatement {
  const SentStatement({
    required this.to,
  });
  
  factory SentStatement.fromJson(Map<String, Object?> json) => _$SentStatementFromJson(json);
  
  final String to;

  Map<String, Object?> toJson() => _$SentStatementToJson(this);
}
