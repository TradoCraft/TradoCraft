// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'assign_pick_list_input.g.dart';

@JsonSerializable()
class AssignPickListInput {
  const AssignPickListInput({
    this.userId,
  });
  
  factory AssignPickListInput.fromJson(Map<String, Object?> json) => _$AssignPickListInputFromJson(json);
  
  /// Who picks the list; null when nobody in particular does.
  @JsonKey(includeIfNull: false,name: 'user_id')
  final String? userId;

  Map<String, Object?> toJson() => _$AssignPickListInputToJson(this);
}
