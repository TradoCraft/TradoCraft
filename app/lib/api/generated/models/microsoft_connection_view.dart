// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'microsoft_connection.dart';

part 'microsoft_connection_view.g.dart';

/// The connection, absent when the company has none.
@JsonSerializable()
class MicrosoftConnectionView {
  const MicrosoftConnectionView({
    this.connection,
  });
  
  factory MicrosoftConnectionView.fromJson(Map<String, Object?> json) => _$MicrosoftConnectionViewFromJson(json);
  
  @JsonKey(includeIfNull: false)
  final MicrosoftConnection? connection;

  Map<String, Object?> toJson() => _$MicrosoftConnectionViewToJson(this);
}
