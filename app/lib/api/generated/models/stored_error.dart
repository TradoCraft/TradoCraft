// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'stored_error.g.dart';

/// One problem of an import, as stored with the job and shown to the person.
@JsonSerializable()
class StoredError {
  const StoredError({
    required this.message,
    required this.row,
    this.column,
    this.fileColumn,
    this.value,
  });
  
  factory StoredError.fromJson(Map<String, Object?> json) => _$StoredErrorFromJson(json);
  
  /// The column the problem concerns; null for the row as a whole.
  @JsonKey(includeIfNull: false)
  final String? column;

  /// The column of the file the refused value came from, as the header names it; absent when.
  /// the problem does not trace back to a cell of the file.
  @JsonKey(includeIfNull: false,name: 'file_column')
  final String? fileColumn;
  final String message;

  /// Line (CSV) or sheet row where the problem is; the header is at its own row.
  final int row;

  /// That cell of the row as the file has it, trimmed; absent for an empty cell and for one.
  /// too long to be the value of a condition.
  @JsonKey(includeIfNull: false)
  final String? value;

  Map<String, Object?> toJson() => _$StoredErrorToJson(this);
}
