// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'year_close_issue.g.dart';

/// Something to look at before the year is closed.
@JsonSerializable()
class YearCloseIssue {
  const YearCloseIssue({
    required this.code,
    required this.message,
  });
  
  factory YearCloseIssue.fromJson(Map<String, Object?> json) => _$YearCloseIssueFromJson(json);
  
  /// Blocking: export_mode, not_ended, earlier_year_open, drafts, ledger_differs, account or.
  /// journal. Not blocking: depreciation_due, posting_off or no_next_year.
  final String code;
  final String message;

  Map<String, Object?> toJson() => _$YearCloseIssueToJson(this);
}
