import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../app/api.dart';
import '../../shared/app_icons.dart';

import '../../l10n/l10n.dart';
import 'attribute_definitions_page.dart';
import 'audit_trail_page.dart';
import 'baseline_types_page.dart';
import 'company_logo_page.dart';
import 'custom_field_definitions_page.dart';
import 'document_templates_page.dart';
import 'identity_providers_page.dart';
import 'imports/imports_page.dart';
import 'modules_page.dart';
import 'packs_page.dart';
import 'price_zones_page.dart';
import 'translations_page.dart';
import 'service_accounts_page.dart';
import 'users_page.dart';
import 'vat_rates_page.dart';

/// Administration: one destination with a switch between users, modules, price zones,
/// attribute definitions, baseline types, identity providers, the audit trail and data import (each shown with its own permission).
class AdminPage extends ConsumerStatefulWidget {
  const AdminPage({super.key, this.initialTab, this.importEntity});

  /// The tab to open (`import`, `zones`, …) when the user may see it.
  final String? initialTab;

  /// The entity the import tab starts with (`products`), from a link of a list.
  final String? importEntity;

  @override
  ConsumerState<AdminPage> createState() => _AdminPageState();
}

class _AdminPageState extends ConsumerState<AdminPage> {
  late String? _tab = widget.initialTab;

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    // User administration needs users.admin; price zones are open to prices.write.
    final isAdmin = can(ref, 'users.admin');
    final tabs = [
      if (isAdmin) 'users',
      if (isAdmin) 'service',
      if (isAdmin) 'modules',
      if (isAdmin) 'company',
      if (isAdmin) 'translations',
      if (isAdmin) 'vat',
      if (can(ref, 'prices.write')) 'zones',
      if (can(ref, 'products.write')) 'attributes',
      if (can(ref, 'products.write')) 'baseline',
      if (can(ref, 'custom_fields.admin')) 'customfields',
      if (can(ref, 'identity.admin')) 'identity',
      if (can(ref, 'audit.view')) 'audit',
      if (can(ref, 'imports.admin')) 'import',
      if (can(ref, 'imports.admin')) 'packs',
      if (can(ref, 'imports.admin')) 'templates',
    ];
    final tab = tabs.contains(_tab) ? _tab! : (tabs.isEmpty ? '' : tabs.first);
    return Column(
      children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(16, 16, 16, 0),
          child: Align(
            alignment: Alignment.centerLeft,
            child: Wrap(
              spacing: 12,
              runSpacing: 8,
              crossAxisAlignment: WrapCrossAlignment.center,
              children: [
                if (tabs.length > 1)
                  SegmentedButton<String>(
                    showSelectedIcon: false,
                    segments: [
                      for (final t in tabs)
                        ButtonSegment(
                          value: t,
                          label: Text(switch (t) {
                            'users' => l.adminUsers,
                            'service' => l.adminServiceAccounts,
                            'modules' => l.adminModules,
                            'company' => l.adminCompany,
                            'translations' => l.adminTranslations,
                            'vat' => l.adminVatRates,
                            'attributes' => l.adminAttributes,
                            'baseline' => l.adminBaselineTypes,
                            'customfields' => l.adminCustomFields,
                            'identity' => l.adminIdentityProviders,
                            'audit' => l.adminAuditTrail,
                            'import' => l.adminImport,
                            'packs' => l.adminPacks,
                            'templates' => l.adminTemplates,
                            _ => l.adminPriceZones,
                          }),
                        ),
                    ],
                    selected: {tab},
                    onSelectionChanged: (s) => setState(() => _tab = s.first),
                  ),
                // The configurator builder lives with the configurators; designers start here too.
                if (can(ref, 'configurator.design'))
                  OutlinedButton.icon(
                    key: const ValueKey('admin-configurators'),
                    onPressed: () => context.push('/configurator/builder'),
                    icon: const Icon(AppIcons.dashboardCustomize),
                    label: Text(l.cfgbDesignTitle),
                  ),
              ],
            ),
          ),
        ),
        Expanded(
          child: switch (tab) {
            'modules' => const ModulesPage(),
            'company' => const CompanyLogoPage(),
            'translations' => const TranslationsPage(),
            'vat' => const VatRatesPage(),
            'zones' => const PriceZonesPage(),
            'attributes' => const AttributeDefinitionsPage(),
            'baseline' => const BaselineTypesPage(),
            'customfields' => const CustomFieldDefinitionsPage(),
            'identity' => const IdentityProvidersPage(),
            'audit' => const AuditTrailPage(),
            'import' => ImportsPage(initialEntity: widget.importEntity),
            'packs' => const PacksPage(),
            'templates' => const DocumentTemplatesPage(),
            'users' => const UsersPage(),
            'service' => const ServiceAccountsPage(),
            _ => const SizedBox.shrink(),
          },
        ),
      ],
    );
  }
}
