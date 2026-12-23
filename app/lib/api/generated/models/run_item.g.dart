// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'run_item.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

RunItem _$RunItemFromJson(Map<String, dynamic> json) => RunItem(
  amount: json['amount'] as String,
  dueDate: DateTime.parse(json['due_date'] as String),
  invoiceId: json['invoice_id'] as String,
  invoiceNumber: json['invoice_number'] as String,
  kind: json['kind'] as String,
  lineId: json['line_id'] as String,
  supplierInvoiceNumber: json['supplier_invoice_number'] as String,
);

Map<String, dynamic> _$RunItemToJson(RunItem instance) => <String, dynamic>{
  'amount': instance.amount,
  'due_date': instance.dueDate.toIso8601String(),
  'invoice_id': instance.invoiceId,
  'invoice_number': instance.invoiceNumber,
  'kind': instance.kind,
  'line_id': instance.lineId,
  'supplier_invoice_number': instance.supplierInvoiceNumber,
};
