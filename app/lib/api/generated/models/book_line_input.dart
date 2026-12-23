// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'book_line_input.g.dart';

@JsonSerializable()
class BookLineInput {
  const BookLineInput({
    this.accountId,
    this.entryId,
    this.label,
    this.lineIds,
    this.partnerId,
    this.partnerType,
    this.paymentRunId,
  });
  
  factory BookLineInput.fromJson(Map<String, Object?> json) => _$BookLineInputFromJson(json);
  
  /// Instead of a partner: the account that takes the movement (bank fees, interest).
  @JsonKey(includeIfNull: false,name: 'account_id')
  final String? accountId;

  /// Instead of booking: a payment registered by hand in the statement's journal that is this.
  /// movement. It is linked, and nothing is booked.
  @JsonKey(includeIfNull: false,name: 'entry_id')
  final String? entryId;

  /// The label of the entry lines; the movement's communication when left out.
  @JsonKey(includeIfNull: false)
  final String? label;

  /// Open items of the partner that the movement settles, in full or in part.
  @JsonKey(includeIfNull: false,name: 'line_ids')
  final List<String>? lineIds;
  @JsonKey(includeIfNull: false,name: 'partner_id')
  final String? partnerId;

  /// customer | supplier: books the movement against the partner's receivable or payable.
  @JsonKey(includeIfNull: false,name: 'partner_type')
  final String? partnerType;

  /// Instead of booking against items: an exported payment run of the statement's bank account.
  /// whose total the movement paid. The run is executed on the movement's booking date.
  @JsonKey(includeIfNull: false,name: 'payment_run_id')
  final String? paymentRunId;

  Map<String, Object?> toJson() => _$BookLineInputToJson(this);
}
