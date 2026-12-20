// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'feed_token_status.g.dart';

/// The caller's feed link: whether one is in force. The link itself is shown only once.
@JsonSerializable()
class FeedTokenStatus {
  const FeedTokenStatus({
    required this.active,
    this.createdAt,
    this.usedAt,
  });
  
  factory FeedTokenStatus.fromJson(Map<String, Object?> json) => _$FeedTokenStatusFromJson(json);
  
  final bool active;
  @JsonKey(includeIfNull: false,name: 'created_at')
  final DateTime? createdAt;

  /// When a calendar program last read the feed (to the minute).
  @JsonKey(includeIfNull: false,name: 'used_at')
  final DateTime? usedAt;

  Map<String, Object?> toJson() => _$FeedTokenStatusToJson(this);
}
