// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'mail_merge_message.dart';

part 'mail_merge_draft.g.dart';

@JsonSerializable()
class MailMergeDraft {
  const MailMergeDraft({
    required this.messages,
    this.documentId,
    this.recipients,
    this.revision,
  });
  
  factory MailMergeDraft.fromJson(Map<String, Object?> json) => _$MailMergeDraftFromJson(json);
  
  /// The PDF that goes with it. Only mail about a recall can go without.
  @JsonKey(includeIfNull: false,name: 'document_id')
  final String? documentId;
  final Map<String, MailMergeMessage> messages;
  @JsonKey(includeIfNull: false)
  final Map<String, String>? recipients;
  @JsonKey(includeIfNull: false)
  final int? revision;

  Map<String, Object?> toJson() => _$MailMergeDraftToJson(this);
}
