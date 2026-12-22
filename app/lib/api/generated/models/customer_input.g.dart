// GENERATED CODE - DO NOT MODIFY BY HAND

part of 'customer_input.dart';

// **************************************************************************
// JsonSerializableGenerator
// **************************************************************************

CustomerInput _$CustomerInputFromJson(Map<String, dynamic> json) =>
    CustomerInput(
      code: json['code'] as String,
      name: json['name'] as String,
      priceZoneId: json['price_zone_id'] as String,
      active: json['active'] as bool?,
      blocked: json['blocked'] as bool?,
      blockedReason: json['blocked_reason'] as String?,
      city: json['city'] as String?,
      countryCode: json['country_code'] as String?,
      deliveryCity: json['delivery_city'] as String?,
      deliveryCountryCode: json['delivery_country_code'] as String?,
      deliveryPostalCode: json['delivery_postal_code'] as String?,
      deliveryStreet: json['delivery_street'] as String?,
      discountPercent: json['discount_percent'] as String?,
      email: json['email'] as String?,
      expectedVersion: (json['expected_version'] as num?)?.toInt(),
      fax: json['fax'] as String?,
      invoiceReference: json['invoice_reference'] as String?,
      language: json['language'] as String?,
      mobile: json['mobile'] as String?,
      paymentTermsDays: (json['payment_terms_days'] as num?)?.toInt(),
      peppolId: json['peppol_id'] as String?,
      phone: json['phone'] as String?,
      postalCode: json['postal_code'] as String?,
      street: json['street'] as String?,
      vatNumber: json['vat_number'] as String?,
      vatRegime: json['vat_regime'] as String?,
      website: json['website'] as String?,
    );

Map<String, dynamic> _$CustomerInputToJson(CustomerInput instance) =>
    <String, dynamic>{
      'active': ?instance.active,
      'blocked': ?instance.blocked,
      'blocked_reason': ?instance.blockedReason,
      'city': ?instance.city,
      'code': instance.code,
      'country_code': ?instance.countryCode,
      'delivery_city': ?instance.deliveryCity,
      'delivery_country_code': ?instance.deliveryCountryCode,
      'delivery_postal_code': ?instance.deliveryPostalCode,
      'delivery_street': ?instance.deliveryStreet,
      'discount_percent': ?instance.discountPercent,
      'email': ?instance.email,
      'expected_version': ?instance.expectedVersion,
      'fax': ?instance.fax,
      'invoice_reference': ?instance.invoiceReference,
      'language': ?instance.language,
      'mobile': ?instance.mobile,
      'name': instance.name,
      'payment_terms_days': ?instance.paymentTermsDays,
      'peppol_id': ?instance.peppolId,
      'phone': ?instance.phone,
      'postal_code': ?instance.postalCode,
      'price_zone_id': instance.priceZoneId,
      'street': ?instance.street,
      'vat_number': ?instance.vatNumber,
      'vat_regime': ?instance.vatRegime,
      'website': ?instance.website,
    };
