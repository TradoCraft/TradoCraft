// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

import 'received_goods.dart';

part 'recall_customer.g.dart';

@JsonSerializable()
class RecallCustomer {
  const RecallCustomer({
    required this.customerId,
    required this.customerName,
    required this.fromTrace,
    required this.goods,
    required this.note,
    this.handledAt,
    this.handledByName,
    this.mail,
    this.mailError,
    this.mailedAt,
  });
  
  factory RecallCustomer.fromJson(Map<String, Object?> json) => _$RecallCustomerFromJson(json);
  
  @JsonKey(name: 'customer_id')
  final String customerId;
  @JsonKey(name: 'customer_name')
  final String customerName;

  /// Found by the trace; otherwise added by hand.
  @JsonKey(name: 'from_trace')
  final bool fromTrace;
  final List<ReceivedGoods> goods;
  @JsonKey(includeIfNull: false,name: 'handled_at')
  final DateTime? handledAt;
  @JsonKey(includeIfNull: false,name: 'handled_by_name')
  final String? handledByName;

  /// The last mail about this recall: queued | sent | failed. Empty when there was none.
  @JsonKey(includeIfNull: false)
  final String? mail;
  @JsonKey(includeIfNull: false,name: 'mail_error')
  final String? mailError;
  @JsonKey(includeIfNull: false,name: 'mailed_at')
  final DateTime? mailedAt;
  final String note;

  Map<String, Object?> toJson() => _$RecallCustomerToJson(this);
}
