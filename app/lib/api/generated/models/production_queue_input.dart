// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'production_queue_input.g.dart';

/// The order of the work of one day.
@JsonSerializable()
class ProductionQueueInput {
  const ProductionQueueInput({
    required this.date,
    required this.operationIds,
  });
  
  factory ProductionQueueInput.fromJson(Map<String, Object?> json) => _$ProductionQueueInputFromJson(json);
  
  /// The day the operations start on.
  final DateTime date;

  /// Every operation that starts on the work centre that day and has not been started, in the.
  /// order in which they are to be done.
  @JsonKey(name: 'operation_ids')
  final List<String> operationIds;

  Map<String, Object?> toJson() => _$ProductionQueueInputToJson(this);
}
