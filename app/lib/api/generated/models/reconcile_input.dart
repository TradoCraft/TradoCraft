// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'reconcile_input.g.dart';

@JsonSerializable()
class ReconcileInput {
  const ReconcileInput({
    required this.lineIds,
  });
  
  factory ReconcileInput.fromJson(Map<String, Object?> json) => _$ReconcileInputFromJson(json);
  
  /// Lines of one reconcilable account and one partner, at least one debit and one credit.
  @JsonKey(name: 'line_ids')
  final List<String> lineIds;

  Map<String, Object?> toJson() => _$ReconcileInputToJson(this);
}
