// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'attendee_response.dart';

part 'respond_input.g.dart';

@JsonSerializable()
class RespondInput {
  const RespondInput({
    required this.response,
  });
  
  factory RespondInput.fromJson(Map<String, Object?> json) => _$RespondInputFromJson(json);
  
  final AttendeeResponse response;

  Map<String, Object?> toJson() => _$RespondInputToJson(this);
}
