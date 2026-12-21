// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'google_connection.dart';

part 'google_connection_view.g.dart';

/// The connection, absent when the company has none.
@JsonSerializable()
class GoogleConnectionView {
  const GoogleConnectionView({
    this.connection,
  });
  
  factory GoogleConnectionView.fromJson(Map<String, Object?> json) => _$GoogleConnectionViewFromJson(json);
  
  @JsonKey(includeIfNull: false)
  final GoogleConnection? connection;

  Map<String, Object?> toJson() => _$GoogleConnectionViewToJson(this);
}
