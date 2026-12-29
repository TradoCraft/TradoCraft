// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'recall_customer_input.g.dart';

@JsonSerializable()
class RecallCustomerInput {
  const RecallCustomerInput({
    required this.customerId,
    this.note,
  });
  
  factory RecallCustomerInput.fromJson(Map<String, Object?> json) => _$RecallCustomerInputFromJson(json);
  
  @JsonKey(name: 'customer_id')
  final String customerId;
  @JsonKey(includeIfNull: false)
  final String? note;

  Map<String, Object?> toJson() => _$RecallCustomerInputToJson(this);
}
