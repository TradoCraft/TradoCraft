// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'stock_trace_event.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

StockTraceEvent _$StockTraceEventFromJson(Map<String, dynamic> json) =>
    StockTraceEvent(
      at: DateTime.parse(json['at'] as String),
      note: json['note'] as String,
      outgoing: json['outgoing'] as bool,
      quantity: json['quantity'] as String,
      reason: json['reason'] as String,
      customerId: json['customer_id'] as String?,
      customerName: json['customer_name'] as String?,
      documentId: json['document_id'] as String?,
      documentNumber: json['document_number'] as String?,
      documentType: json['document_type'] as String?,
      supplierId: json['supplier_id'] as String?,
      supplierName: json['supplier_name'] as String?,
    );

Map<String, dynamic> _$StockTraceEventToJson(StockTraceEvent instance) =>
    <String, dynamic>{
      'at': instance.at.toIso8601String(),
      'customer_id': ?instance.customerId,
      'customer_name': ?instance.customerName,
      'document_id': ?instance.documentId,
      'document_number': ?instance.documentNumber,
      'document_type': ?instance.documentType,
      'note': instance.note,
      'outgoing': instance.outgoing,
      'quantity': instance.quantity,
      'reason': instance.reason,
      'supplier_id': ?instance.supplierId,
      'supplier_name': ?instance.supplierName,
    };
