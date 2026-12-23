// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'bank_line_part.dart';

part 'book_bank_line.g.dart';

@JsonSerializable()
class BookBankLine {
  const BookBankLine({
    required this.parts,
  });
  
  factory BookBankLine.fromJson(Map<String, Object?> json) => _$BookBankLineFromJson(json);
  
  final List<BankLinePart> parts;

  Map<String, Object?> toJson() => _$BookBankLineToJson(this);
}
