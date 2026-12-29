// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'mail_merge_draft.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

MailMergeDraft _$MailMergeDraftFromJson(Map<String, dynamic> json) =>
    MailMergeDraft(
      messages: (json['messages'] as Map<String, dynamic>).map(
        (k, e) =>
            MapEntry(k, MailMergeMessage.fromJson(e as Map<String, dynamic>)),
      ),
      documentId: json['document_id'] as String?,
      recipients: (json['recipients'] as Map<String, dynamic>?)?.map(
        (k, e) => MapEntry(k, e as String),
      ),
      revision: (json['revision'] as num?)?.toInt(),
    );

Map<String, dynamic> _$MailMergeDraftToJson(MailMergeDraft instance) =>
    <String, dynamic>{
      'document_id': ?instance.documentId,
      'messages': instance.messages,
      'recipients': ?instance.recipients,
      'revision': ?instance.revision,
    };
