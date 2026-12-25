// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'disposal_preview.g.dart';

/// What a disposal would book.
@JsonSerializable()
class DisposalPreview {
  const DisposalPreview({
    required this.bookValue,
    required this.depreciation,
    required this.result,
  });
  
  factory DisposalPreview.fromJson(Map<String, Object?> json) => _$DisposalPreviewFromJson(json);
  
  /// The book value after that.
  @JsonKey(name: 'book_value')
  final String bookValue;

  /// The depreciation that is posted first, up to the day.
  final String depreciation;

  /// The proceeds less the book value.
  final String result;

  Map<String, Object?> toJson() => _$DisposalPreviewToJson(this);
}
