import '../../app/shell.dart';
import '../../l10n/l10n.dart';
import 'model.dart';

/// Includes the in-module tab when the module alone does not locate the task.
String? tutorialMenuPath(
  AppLocalizations l,
  Mission mission,
  MissionStep step,
) {
  final route = step.route;
  if (route == null) return null;
  final module = moduleMenuPath(l, route);
  if (module.isEmpty) return null;
  final tab = switch ((mission.id, step.id)) {
    ('conveyors', 'bomTab' || 'revision' || 'lines' || 'activate') =>
      l.billOfMaterials,
    ('suppliers', _)
        when route == '/purchasing' || route.startsWith('/suppliers/') =>
      l.purchSuppliers,
    (_, _)
        when route.startsWith('/purchase-orders/') ||
            (route == '/purchasing' && mission.id == 'buying') =>
      l.purchOrders,
    (_, _) when route.startsWith('/supplier-invoices/') =>
      l.finSupplierInvoices,
    (_, _) when route == '/stock/warehouses' => l.stockWarehouses,
    (_, _) when route == '/stock/value' => l.stockValueTitle,
    (_, _) when route.startsWith('/stock/transfers') => l.transferTitle,
    (_, _) when route == '/stock/count-plan' =>
      '${l.stockCounts} › ${l.countPlanTitle}',
    (_, _) when route == '/stock/count-accuracy' =>
      '${l.stockCounts} › ${l.accuracyTitle}',
    (_, _) when route.startsWith('/stock/lots') => l.lotsTitle,
    (_, _) when route.startsWith('/stock/recalls') => l.recallsTitle,
    ('cycle', _) when route.startsWith('/stock/counts') => l.stockCounts,
    (_, _) when route == '/stock/put-away' => l.putAwayTitle,
    (_, _) when route == '/stock/replenishment' => l.replenishTitle,
    (_, _) when route == '/stock/replenishment/levels' =>
      '${l.replenishTitle} › ${l.replenishLevels}',
    (_, _) when route == '/stock/put-away/rules' =>
      '${l.putAwayTitle} › ${l.putAwayRules}',
    ('landed', 'value') => l.stockValueTitle,
    ('benches', _) when route.startsWith('/products/') => l.billOfMaterials,
    (_, _) when route == '/production/work-centres' => l.productionWorkCentres,
    ('fullBench', _) when route.startsWith('/products/') => l.billOfMaterials,
    (_, _) when route.startsWith('/production/board') =>
      '${l.productionCapacity} › ${l.productionBoardTitle}',
    (_, _) when route == '/production/divisions' => l.productionDivisions,
    (_, _) when route == '/production/release' => l.productionToRelease,
    ('chances', _) when route == '/opportunities' => l.kanbanViewBoard,
    (_, _) when route == '/reports/new' => l.crNew,
    (_, _) when route == '/reports/schedules' => l.rsOpen,
    (_, _) when route == '/mrp' => l.mrpTitle,
    (_, _) when route == '/mrp/forecasts' =>
      '${l.mrpTitle} › ${l.mrpForecasts}',
    ('ahead', _)
        when route == '/purchasing' || route.startsWith('/suppliers/') =>
      l.purchSuppliers,
    (_, _) when route == '/helpdesk/automation' =>
      '${l.helpdeskSettings} › ${l.automationRules}',
    (_, _) when route == '/helpdesk/answers' => l.preparedAnswers,
    ('invoices', 'tolerances') => l.finSettings,
    ('invoices', 'second') => l.finSupplierInvoices,
    ('prices', 'openAdmin' || 'zone') => l.adminPriceZones,
    ('prices', 'priceExport' || 'priceHome') => l.prices,
    (
      'attributes',
      'openAdmin' ||
          'relays' ||
          'fets' ||
          'digitalInputs' ||
          'analog420' ||
          'rs485Ports' ||
          'i2cBus' ||
          'licensedOutputs',
    ) =>
      l.adminAttributes,
    ('attributes', 'suitabilityTab' || 'fillProperties') => l.suitabilityTab,
    ('delivering', 'draft' || 'post') ||
    ('bank', 'paid') ||
    ('credit', 'open' || 'draft' || 'post') => l.cbCustomerInvoices,
    ('books', 'setup' || 'automatic' || 'earlier') => l.accPosting,
    ('books', 'entry') => l.accEntries,
    ('bank', 'account' || 'statement' || 'confirm') => l.accBank,
    ('paying', 'account' || 'check') => l.sbaTitle,
    ('paying', 'alone') => l.finSettings,
    ('paying', 'prepare' || 'approve' || 'file') => l.payRuns,
    ('paying', 'state') => l.finSupplierInvoices,
    ('figures', 'profit' || 'balance' || 'cash') ||
    ('vat', 'open' || 'clients') => l.accReports,
    ('yearEnd', 'open' || 'next' || 'official' || 'close') => l.accYears,
    ('figures', 'aged') || ('credit', 'owed') => l.accAged,
    ('scanning', 'count' || 'scan') => l.stockCounts,
    ('offers', 'product' || 'breaks' || 'later') => l.purchSuppliers,
    ('offers', 'order') => l.purchOrders,
    ('assets', 'category' || 'month') => l.accAssets,
    ('assets' || 'landed', 'invoice') => l.finSupplierInvoices,
    ('assets', 'profit') || ('budgets', 'compare') => l.accReports,
    ('budgets', 'centre') => l.accCostCentres,
    ('budgets', 'budget') => l.accBudgets,
    ('budgets', 'order') => l.purchOrders,
    ('picking', _) when route.startsWith('/delivery/pick-lists') =>
      l.whPickLists,
    _ => null,
  };
  return [...module, ?tab].join(' › ');
}

/// The actual controls and fields used in the manual flow. The chapter text
/// supplies the exercise values and explains the expected result.
List<String> tutorialManualActions(
  AppLocalizations l,
  Mission mission,
  MissionStep step,
) => switch ((mission.id, step.id)) {
  (_, 'warehouse') => [
    l.stockNewWarehouse,
    [l.code, l.name].join(', '),
    l.save,
  ],
  ('conveyors', 'motor1p' || 'motor' || 'vfd' || 'conveyor') ||
  (
    'plc',
    'base' || 'lic30' || 'lic50' || 'lic100' || 'expansion' || 'master',
  ) ||
  ('displays', 'display' || 'swipe' || 'temp') ||
  ('sensors', 'ir' || 'analog' || 'pusher' || 'labeler') => [
    l.newProduct,
    [l.code, l.name, l.type].join(', '),
    l.save,
  ],
  ('conveyors', 'revision') => [l.newRevision],
  ('conveyors', 'lines') => [l.addComponent, l.saveDraft],
  ('conveyors', 'activate') => [l.activate],
  ('suppliers', 'supplierA' || 'supplierB') => [
    l.purchNewSupplier,
    [l.code, l.name].join(', '),
    l.save,
  ],
  ('suppliers', _) => [
    l.purchPriceList,
    l.purchAddProduct,
    [l.unitPrice, l.purchLeadTimeDays, l.purchMoq].join(', '),
    l.save,
  ],
  ('buying', 'order') => [
    l.purchNewOrder,
    l.purchSupplier,
    [l.products, l.quantity].join(', '),
    l.save,
  ],
  ('buying', 'approve') => [l.purchApprove],
  ('buying', 'send') => [l.send],
  ('buying', 'receiveRest') => [
    l.purchReceiveGoods,
    [l.purchReceiveDestination, l.purchReceiveQty].join(', '),
    l.purchReceiveGoods,
  ],
  ('manufacturing', 'division') => [
    l.productionDivisionAdd,
    [l.code, l.name, l.productionDivisionMembers].join(', '),
    l.save,
  ],
  ('prices', 'zone') => [
    l.newPriceZone,
    [l.code, l.name].join(', '),
    l.save,
  ],
  ('prices', 'priceExport' || 'priceHome') => [
    l.newPrice,
    [l.priceZone, l.unitPrice].join(', '),
    l.save,
  ],
  ('customer', 'createCustomer') => [
    l.newCustomer,
    [l.code, l.name, l.vatNumber, l.priceZone].join(', '),
    l.save,
  ],
  ('customer', 'linked') => [l.customer, l.saveChanges],
  ('quotation', 'create') => [
    l.newQuotation,
    l.customer,
    [l.products, l.quantity].join(', '),
    l.save,
  ],
  ('attributes', 'needs') => [
    l.newProduct,
    [l.code, l.name, l.type].join(', '),
    l.save,
  ],
  (
    'attributes',
    'relays' ||
        'fets' ||
        'digitalInputs' ||
        'analog420' ||
        'rs485Ports' ||
        'i2cBus' ||
        'licensedOutputs',
  ) =>
    [
      l.newAttrDef,
      [l.attrKey, l.attrLabel, l.type, l.attrScope].join(', '),
      l.save,
    ],
  ('attributes', 'fillProperties') => [l.suitabilityTab, l.save],
  _ => const [],
};
