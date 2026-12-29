import 'package:flutter/widgets.dart';

import '../api/generated/models/company.dart';
import 'app_localizations.dart';
import 'language_names.dart';

export 'app_localizations.dart';
export 'language_names.dart';

extension L10nContext on BuildContext {
  AppLocalizations get l10n => AppLocalizations.of(this);
}

/// The content languages a server from before ADR 0101 supports (it sends no list).
const legacyContentLanguages = ['nl', 'fr', 'en', 'de', 'es'];

List<String> _contentLanguages = legacyContentLanguages;

/// The active company's content languages in their configured order (ADR 0101): what language
/// pickers for customer-facing content offer. Follows `GET /me` ([setContentLanguages]).
List<String> get languageCodes => _contentLanguages;

/// Sets [languageCodes]; called whenever `/me` is loaded.
void setContentLanguages(List<String> languages) {
  _contentLanguages = List.unmodifiable(
    languages.isEmpty ? legacyContentLanguages : languages,
  );
}

/// The content languages to offer for a record whose language is [current]: the company's,
/// plus [current] when it is no longer one of them (so the stored value is not lost).
List<String> languageChoices(String? current) => [
  ...languageCodes,
  if (current != null && current.isNotEmpty && !languageCodes.contains(current))
    current,
];

/// A language's own name (endonym), e.g. for a language picker; the code when unknown.
String languageName(String code) => languageNames[code]?.$2 ?? code;

/// A language's English name; the code when unknown.
String languageEnglishName(String code) => languageNames[code]?.$1 ?? code;

/// The content languages of [company] in their configured order (ADR 0101); the languages of a
/// server from before ADR 0101 when it sent no list.
List<String> companyLanguagesOf(Company? company) {
  final list = company?.languages;
  if (list != null && list.isNotEmpty) return list;
  return legacyContentLanguages;
}

/// Labels for values that come from the API as codes.
extension CodeLabels on AppLocalizations {
  String quotationStatus(String s) => switch (s) {
    'draft' => statusDraft,
    'sent' => statusSent,
    'accepted' => statusAccepted,
    'rejected' => statusRejected,
    'superseded' => statusSuperseded,
    _ => s,
  };

  String orderStatus(String s) => switch (s) {
    'draft' => statusDraft,
    'sent' => statusSent,
    'confirmed' => confirmed,
    'cancelled' => cancelled,
    'superseded' => statusSuperseded,
    'in_planning' => orderStatusInPlanning,
    'planned' => orderStatusPlanned,
    'in_production' => orderStatusInProduction,
    'ready_for_shipping' => orderStatusReadyForShipping,
    'partially_shipped' => orderStatusPartiallyShipped,
    'shipped' => orderStatusShipped,
    _ => s,
  };

  /// What the customer sees of an order's state: a sent revision waits for their confirmation.
  String portalOrderStatus(String s) =>
      s == 'sent' ? orderAwaitingConfirmation : orderStatus(s);

  String orderPriority(String s) => switch (s) {
    'low' => priorityLow,
    'normal' => priorityNormal,
    'expedite' => priorityExpedite,
    _ => s,
  };

  String relationKind(String s) => switch (s) {
    'compatible' => relationKindCompatible,
    'incompatible' => relationKindIncompatible,
    'suggested' => relationKindSuggested,
    _ => s,
  };

  /// Why a product is suggested: `rule` or `often_bought_together`.
  String suggestionReason(String s) => switch (s) {
    'rule' => suggestionReasonRule,
    'often_bought_together' => suggestionReasonOften,
    _ => s,
  };

  /// Result of a power grid check (`compatible`, `incompatible`, ...).
  String powerStatus(String s) => switch (s) {
    'compatible' => powerStatusCompatible,
    'incompatible' => powerStatusIncompatible,
    'needs_external_supply' => powerStatusExternal,
    'not_applicable' => powerStatusNotApplicable,
    'unknown_grid' => powerStatusUnknown,
    _ => s,
  };

  String currentTypeName(String s) => switch (s) {
    'ac' => currentAc,
    'dc' => currentDc,
    _ => s,
  };

  /// Kind of a quotation or order warning.
  String warningKind(String s) => switch (s) {
    'power_grid' => warningKindPowerGrid,
    'incompatible_products' => warningKindIncompatible,
    _ => s,
  };

  String purposeName(String s) => switch (s) {
    'installation' => purposeInstallation,
    'stock' => purposeStock,
    _ => s,
  };

  /// A quotation's shipping status (`not_required`, `pending`, `quoted`) or a shipping request's
  /// status (`open`, `requested`, `quoted`, `cancelled`).
  String shippingStatus(String s) => switch (s) {
    'not_required' => shippingNotRequired,
    'pending' => shippingPending,
    'quoted' => shippingQuoted,
    'open' => requestStatusOpen,
    'requested' => shippingRequested,
    'cancelled' => cancelled,
    _ => s,
  };

  String priorityRequestStatus(String s) => switch (s) {
    'open' => requestStatusOpen,
    'applied' => requestStatusApplied,
    'dismissed' => requestStatusDismissed,
    _ => s,
  };

  String opportunityStage(String s) => switch (s) {
    'lead' => stageLead,
    'qualified' => stageQualified,
    'proposal' => stageProposal,
    'negotiation' => stageNegotiation,
    'won' => stageWon,
    'lost' => stageLost,
    _ => s,
  };

  String ticketStatus(String s) => switch (s) {
    'new' => ticketStatusNew,
    'open' => ticketStatusOpen,
    'pending_customer' => ticketStatusPendingCustomer,
    'pending_internal' => ticketStatusPendingInternal,
    'closed' => ticketStatusClosed,
    _ => s,
  };

  String ticketPriority(String s) => switch (s) {
    'low' => priorityLow,
    'normal' => priorityNormal,
    'high' => priorityHigh,
    'urgent' => priorityUrgent,
    _ => s,
  };

  String ticketCategory(String s) => switch (s) {
    'question' => categoryQuestion,
    'lead' => categoryLead,
    'quote_change' => categoryQuoteChange,
    'order_confirmation' => categoryOrderConfirmation,
    'production_question' => categoryProductionQuestion,
    'service' => categoryService,
    'complaint' => categoryComplaint,
    'other' => categoryOther,
    _ => s,
  };

  String productType(String s) => switch (s) {
    'purchased' => productTypePurchased,
    'manufactured' => productTypeManufactured,
    'configurable' => productTypeConfigurable,
    'service' => productTypeService,
    _ => s,
  };

  /// The pricing flags of a product as a short text, e.g. "net, price on request"; empty for a
  /// plain list price.
  String pricingFlags({
    required bool nonDiscountable,
    required bool priceOnRequest,
    required bool priceIsIndicative,
  }) => [
    if (nonDiscountable) pricingNet,
    if (priceOnRequest) pricingOnRequest,
    if (priceIsIndicative) pricingIndicative,
  ].join(', ');

  String rebateSource(String s) => switch (s) {
    'product' => rebateSourceProduct,
    'family' => rebateSourceFamily,
    'general' => rebateSourceGeneral,
    'net' => pricingNet,
    _ => s,
  };

  String serialStatus(String s) => switch (s) {
    'in_stock' => serialInStock,
    'built_in' => serialBuiltIn,
    'delivered' => serialDelivered,
    'installed' => serialInstalled,
    'scrapped' => serialScrapped,
    _ => s,
  };

  String trackingLabel(String s) => switch (s) {
    'serial' => serial,
    'lot' => stockTrackingLot,
    _ => '',
  };

  String stockReason(String s) => switch (s) {
    'manual_receipt' => stockReasonManualReceipt,
    'purchase_receipt' => stockReasonPurchaseReceipt,
    'return' => stockReasonReturn,
    'consumption' => stockReasonConsumption,
    'shipment' => stockReasonShipment,
    'scrap' => stockReasonScrap,
    'repair_use' => stockReasonRepairUse,
    'transfer' => stockTransfer,
    'van_replenishment' => stockReasonVanReplenishment,
    'put_away' => putAwayTitle,
    'replenishment' => replenishTitle,
    'transfer_sent' => stockReasonTransferSent,
    'transfer_received' => stockReasonTransferReceived,
    'transfer_returned' => stockReasonTransferReturned,
    'transit_loss' => stockReasonTransitLoss,
    'count' => stockReasonCount,
    'correction' => stockReasonCorrection,
    'reversal' => stockReasonReversal,
    'production_output' => stockReasonProductionOutput,
    'opening_balance' => stockReasonOpeningBalance,
    _ => s,
  };

  /// What changed the cost price of a product: a stock move, or a booking on its value alone.
  String stockCostReason(String s) => switch (s) {
    'invoice_price' => stockCostReasonInvoice,
    'landed_cost' => stockCostReasonLanded,
    'opening' => stockCostReasonOpening,
    _ => stockReason(s),
  };

  /// The status of a transfer between warehouses (ADR 0155).
  String transferStatus(String s) => switch (s) {
    'draft' => statusDraft,
    'in_transit' => transferStatusInTransit,
    'done' => whStatusCompleted,
    'cancelled' => cancelled,
    _ => s,
  };

  String locationPurpose(String s) => switch (s) {
    'receiving' => locationPurposeReceiving,
    'storage' => locationPurposeStorage,
    'picking' => locationPurposePicking,
    'packing' => locationPurposePacking,
    'shipping' => locationPurposeShipping,
    'quarantine' => locationPurposeQuarantine,
    _ => s,
  };

  String lotStatus(String s) => switch (s) {
    'available' => lotStatusAvailable,
    'quarantine' => lotStatusQuarantine,
    'blocked' => lotStatusBlocked,
    _ => s,
  };

  String countStatus(String s) => switch (s) {
    'counting' => countStatusCounting,
    'posted' => countStatusPosted,
    'cancelled' => cancelled,
    _ => s,
  };

  String bomStatus(String s) => switch (s) {
    'draft' => statusDraft,
    'active' => bomActive,
    'obsolete' => bomObsolete,
    _ => s,
  };

  /// The name of a weekday: 1 (Monday) to 7 (Sunday).
  String weekdayName(int day) => switch (day) {
    1 => weekdayMonday,
    2 => weekdayTuesday,
    3 => weekdayWednesday,
    4 => weekdayThursday,
    5 => weekdayFriday,
    6 => weekdaySaturday,
    _ => weekdaySunday,
  };

  String closureKind(String s) => switch (s) {
    'holiday' => closureKindHoliday,
    'collective_leave' => closureKindCollectiveLeave,
    'inventory' => closureKindInventory,
    'works' => closureKindWorks,
    _ => closureKindOther,
  };

  String deliveryStatus(String s) => switch (s) {
    'planned' => deliveryStatusPlanned,
    'shipped' => deliveryStatusShipped,
    'cancelled' => cancelled,
    _ => s,
  };

  /// The status of a pick list (ADR 0144).
  String pickListStatus(String s) => switch (s) {
    'open' => whStatusOpen,
    'completed' => whStatusCompleted,
    'cancelled' => cancelled,
    _ => s,
  };

  /// Why less was picked than asked.
  String shortReason(String s) => switch (s) {
    'not_found' => whReasonNotFound,
    'too_few' => whReasonTooFew,
    'damaged' => whReasonDamaged,
    _ => whReasonOther,
  };

  /// The kind of a package of a delivery.
  String packageType(String s) => switch (s) {
    'box' => whTypeBox,
    'pallet' => whTypePallet,
    'crate' => whTypeCrate,
    'envelope' => whTypeEnvelope,
    _ => whTypeOther,
  };

  /// What happens when a delivery is planned on a day the customer is closed.
  String closurePolicy(String s) => switch (s) {
    'override' => closurePolicyOverride,
    'block' => closurePolicyBlock,
    _ => closurePolicyWarn,
  };

  String productionStatus(String s) => switch (s) {
    'released' => productionStatusReleased,
    'in_progress' => productionStatusInProgress,
    'completed' => productionStatusCompleted,
    'cancelled' => cancelled,
    _ => s,
  };

  String productionOperationStatus(String s) => switch (s) {
    'pending' => productionOperationPending,
    'in_progress' => productionStatusInProgress,
    'done' => productionOperationDone,
    'skipped' => productionOperationSkipped,
    _ => s,
  };

  String contactRole(String s) => switch (s) {
    'sales_contact' => roleSalesContact,
    'technical' => roleTechnical,
    'purchasing' => rolePurchasing,
    'invoicing' => roleInvoicing,
    'management' => roleManagement,
    'quality' => roleQuality,
    _ => roleOther,
  };

  String personTitleLabel(String s) => switch (s) {
    'mr' => titleMr,
    'ms' => titleMs,
    _ => titleNone,
  };

  String phoneLabel(String s) => switch (s) {
    'work' => phoneWork,
    'mobile' => phoneMobile,
    'direct' => phoneDirect,
    _ => phoneOther,
  };

  String repairStatus(String s) => switch (s) {
    'announced' => repairStatusAnnounced,
    'received' => repairStatusReceived,
    'routed' => repairStatusRouted,
    'in_progress' => repairStatusInProgress,
    'waiting_customer' => repairStatusWaitingCustomer,
    'waiting_parts' => repairStatusWaitingParts,
    'completed' => repairStatusCompleted,
    'shipped' => repairStatusShipped,
    'cancelled' => repairStatusCancelled,
    _ => s,
  };

  String packageStatus(String s) => switch (s) {
    'registered' => pkgStatusRegistered,
    'opened' => pkgStatusOpened,
    'linked' => pkgStatusLinked,
    'closed' => pkgStatusClosed,
    _ => s,
  };

  String packageKind(String s) => switch (s) {
    'repair' => packageKindRepair,
    'other' => packageKindOther,
    'return_to_sender' => packageKindReturn,
    _ => s,
  };

  String packageConditionLabel(String s) => switch (s) {
    'intact' => conditionIntact,
    'damaged' => conditionDamaged,
    'opened' => conditionOpened,
    'wet' => conditionWet,
    _ => s,
  };

  String reasonLabel(String s) => switch (s) {
    'serial' => reasonSerial,
    'customer' => reasonCustomer,
    'reference' => reasonReference,
    'ticket' => reasonTicket,
    'product' => reasonProduct,
    'recent' => reasonRecent,
    _ => s,
  };

  /// What the customer sees of a repair's state (the API simplifies it).
  String portalRepairStatus(String s) => switch (s) {
    'announced' => repairPortalAnnounced,
    'in_repair' => repairPortalInRepair,
    'waiting_customer' => repairPortalWaitingCustomer,
    'ready' => repairPortalReady,
    'shipped' => repairStatusShipped,
    _ => repairStatusCancelled,
  };

  String warrantyLabel(String s) => switch (s) {
    'in_warranty' => warrantyIn,
    'out_of_warranty' => warrantyOut,
    'void' => warrantyVoid,
    _ => warrantyUnknown,
  };

  String jobKind(String s) => switch (s) {
    'installation' => jobKindInstallation,
    'maintenance' => jobKindMaintenance,
    'repair' => jobKindRepair,
    'inspection' => jobKindInspection,
    _ => jobKindOther,
  };

  String jobStatus(String s) => switch (s) {
    'planned' => jobPlanned,
    'in_progress' => jobInProgress,
    'completed' => jobCompleted,
    _ => jobCancelled,
  };

  /// How the portal shows a ticket's state; internal states read as "in progress".
  String portalTicketStatus(String s) => switch (s) {
    'closed' => ticketClosed,
    'pending_customer' => ticketWaitingForYou,
    _ => ticketInProgress,
  };

  /// Display name of a role code; unknown codes show as they are.
  String roleName(String code) => switch (code) {
    'admin' => userRoleAdmin,
    'sales_manager' => userRoleSalesManager,
    'sales' => userRoleSales,
    'support' => userRoleSupport,
    'production' => userRoleProduction,
    'warehouse' => userRoleWarehouse,
    'product_manager' => userRoleProductManager,
    'workshop' => userRoleWorkshop,
    'technician' => userRoleTechnician,
    'dispatcher' => userRoleDispatcher,
    'logistics' => userRoleLogistics,
    'viewer' => userRoleViewer,
    'finance' => userRoleFinance,
    'accountant' => userRoleAccountant,
    'deployer' => userRoleDeployer,
    _ => code,
  };

  /// Display name of a module code; unknown codes show as they are.
  String moduleName(String code) => switch (code) {
    'customers' => moduleCustomers,
    'products' => moduleProducts,
    'sales' => moduleSales,
    'engineering' => moduleEngineering,
    'inventory' => moduleInventory,
    'helpdesk' => moduleHelpdesk,
    'kb' => moduleKb,
    'repairs' => moduleRepairs,
    'field' => moduleField,
    'delivery' => moduleDelivery,
    'production' => moduleProduction,
    'finance' => moduleFinance,
    'todo' => moduleTodo,
    'calendar' => moduleCalendar,
    'accounting' => moduleAccounting,
    _ => code,
  };
}

/// Roles a contact can have at a customer, as the API names them.
const contactRoles = [
  'sales_contact',
  'technical',
  'purchasing',
  'invoicing',
  'management',
  'quality',
  'other',
];

/// Why a customer is closed, as the API names the kinds.
const closureKinds = [
  'holiday',
  'collective_leave',
  'inventory',
  'works',
  'other',
];

/// Minutes as "1 h 05 min" (or "45 min").
String minutesText(int minutes) {
  final h = minutes ~/ 60, m = minutes % 60;
  return h == 0 ? '$m min' : '$h h ${m.toString().padLeft(2, '0')} min';
}
