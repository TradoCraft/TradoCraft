// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'recall_customer_update.g.dart';

@JsonSerializable()
class RecallCustomerUpdate {
  const RecallCustomerUpdate({
    required this.handled,
    this.note,
  });
  
  factory RecallCustomerUpdate.fromJson(Map<String, Object?> json) => _$RecallCustomerUpdateFromJson(json);
  
  /// Dealt with: gets no more mail about this recall.
  final bool handled;
  @JsonKey(includeIfNull: false)
  final String? note;

  Map<String, Object?> toJson() => _$RecallCustomerUpdateToJson(this);
}
