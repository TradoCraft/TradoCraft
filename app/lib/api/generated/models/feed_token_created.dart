// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'feed_token_created.g.dart';

/// A new feed link. Store it now: it cannot be shown again.
@JsonSerializable()
class FeedTokenCreated {
  const FeedTokenCreated({
    required this.createdAt,
    required this.path,
    required this.token,
  });
  
  factory FeedTokenCreated.fromJson(Map<String, Object?> json) => _$FeedTokenCreatedFromJson(json);
  
  @JsonKey(name: 'created_at')
  final DateTime createdAt;

  /// `/api/v1/calendar/feed/{token}.ics`: put the API's address in front of it.
  final String path;
  final String token;

  Map<String, Object?> toJson() => _$FeedTokenCreatedToJson(this);
}
