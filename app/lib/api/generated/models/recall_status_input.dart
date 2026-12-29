// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'recall_status.dart';

part 'recall_status_input.g.dart';

@JsonSerializable()
class RecallStatusInput {
  const RecallStatusInput({
    required this.status,
  });
  
  factory RecallStatusInput.fromJson(Map<String, Object?> json) => _$RecallStatusInputFromJson(json);
  
  final RecallStatus status;

  Map<String, Object?> toJson() => _$RecallStatusInputToJson(this);
}
