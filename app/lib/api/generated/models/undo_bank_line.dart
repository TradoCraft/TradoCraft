// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'undo_bank_line.g.dart';

@JsonSerializable()
class UndoBankLine {
  const UndoBankLine({
    required this.entryId,
  });
  
  factory UndoBankLine.fromJson(Map<String, Object?> json) => _$UndoBankLineFromJson(json);
  
  /// The entry the movement is booked or linked to, as it was looked at.
  @JsonKey(name: 'entry_id')
  final String entryId;

  Map<String, Object?> toJson() => _$UndoBankLineToJson(this);
}
