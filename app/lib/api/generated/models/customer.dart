// coverage:ignore-file
// GENERATED CODE - DO NOT MODIFY BY HAND
// ignore_for_file: type=lint, unused_import, invalid_annotation_target, unnecessary_import

import 'package:json_annotation/json_annotation.dart';

part 'customer.g.dart';

@JsonSerializable()
class Customer {
  const Customer({
    required this.active,
    required this.city,
    required this.code,
    required this.countryCode,
    required this.id,
    required this.language,
    required this.name,
    required this.postalCode,
    required this.street,
    required this.vatRegime,
    this.blocked,
    this.blockedReason,
    this.deliveryCity,
    this.deliveryCountryCode,
    this.deliveryPostalCode,
    this.deliveryStreet,
    this.discountPercent,
    this.email,
    this.fax,
    this.invoiceReference,
    this.mobile,
    this.paymentTermsDays,
    this.peppolId,
    this.phone,
    this.priceZoneCode,
    this.priceZoneId,
    this.vatNumber,
    this.version,
    this.website,
  });
  
  factory Customer.fromJson(Map<String, Object?> json) => _$CustomerFromJson(json);
  
  final bool active;

  /// A blocked customer gets no new quotations or orders (existing documents, invoicing and the.
  /// portal are not affected). Not the same as inactive. Applies in every company (ADR 0120).
  @JsonKey(includeIfNull: false)
  final bool? blocked;

  /// Why the customer is blocked; empty when not blocked.
  @JsonKey(includeIfNull: false,name: 'blocked_reason')
  final String? blockedReason;
  final String city;
  final String code;
  @JsonKey(name: 'country_code')
  final String countryCode;
  @JsonKey(includeIfNull: false,name: 'delivery_city')
  final String? deliveryCity;
  @JsonKey(includeIfNull: false,name: 'delivery_country_code')
  final String? deliveryCountryCode;
  @JsonKey(includeIfNull: false,name: 'delivery_postal_code')
  final String? deliveryPostalCode;

  /// Delivery address, when it differs from the main address. All four empty or null: deliveries.
  /// go to the main address. When any is set, `delivery_country_code` is set too.
  @JsonKey(includeIfNull: false,name: 'delivery_street')
  final String? deliveryStreet;
  @JsonKey(includeIfNull: false,name: 'discount_percent')
  final String? discountPercent;
  @JsonKey(includeIfNull: false)
  final String? email;
  @JsonKey(includeIfNull: false)
  final String? fax;
  final String id;

  /// What the customer wants to see on every electronic invoice, such as a department.
  @JsonKey(includeIfNull: false,name: 'invoice_reference')
  final String? invoiceReference;
  final String language;
  @JsonKey(includeIfNull: false)
  final String? mobile;
  final String name;
  @JsonKey(includeIfNull: false,name: 'payment_terms_days')
  final int? paymentTermsDays;

  /// The customer's address on the Peppol network as `scheme:value`, for example.
  /// `0208:0403170701`. Empty: unknown, or the one that follows from a Belgian VAT number.
  @JsonKey(includeIfNull: false,name: 'peppol_id')
  final String? peppolId;
  @JsonKey(includeIfNull: false)
  final String? phone;
  @JsonKey(name: 'postal_code')
  final String postalCode;
  @JsonKey(includeIfNull: false,name: 'price_zone_code')
  final String? priceZoneCode;
  @JsonKey(includeIfNull: false,name: 'price_zone_id')
  final String? priceZoneId;
  final String street;
  @JsonKey(includeIfNull: false,name: 'vat_number')
  final String? vatNumber;

  /// `domestic` (VAT charged), `domestic_reverse_charge`, `intra_eu` (reverse charge) or `outside_eu`.
  @JsonKey(name: 'vat_regime')
  final String vatRegime;

  /// Raised on every change. Send it back as `expected_version` when saving: a customer someone.
  /// else changed meanwhile is refused (409 `record_changed`).
  @JsonKey(includeIfNull: false)
  final int? version;
  @JsonKey(includeIfNull: false)
  final String? website;

  Map<String, Object?> toJson() => _$CustomerToJson(this);
}
