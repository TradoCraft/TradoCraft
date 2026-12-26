import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/search_picker.dart';
import '../tutorial/targets.dart';
import 'account_field.dart';
import 'accounting_repository.dart';

/// The VAT regimes a tax mapping is for.
const vatRegimes = [
  'domestic',
  'domestic_reverse_charge',
  'intra_eu',
  'outside_eu',
];

/// The localized name of a VAT regime.
String vatRegimeLabel(AppLocalizations l, String regime) => switch (regime) {
  'domestic' => l.vatRegimeDomestic,
  'domestic_reverse_charge' => l.vatRegimeDomesticReverseCharge,
  'intra_eu' => l.vatRegimeIntraEu,
  'outside_eu' => l.vatRegimeOutsideEu,
  _ => regime,
};

/// The same for a purchase: how the supplier charges VAT.
String purchaseRegimeLabel(AppLocalizations l, String regime) =>
    switch (regime) {
      'domestic' => l.purchRegimeDomestic,
      'domestic_reverse_charge' => l.purchRegimeReverseCharge,
      'intra_eu' => l.purchRegimeIntraEu,
      'outside_eu' => l.purchRegimeOutsideEu,
      _ => regime,
    };

String _regimeOf(AppLocalizations l, String direction, String regime) =>
    direction == 'purchase'
    ? purchaseRegimeLabel(l, regime)
    : vatRegimeLabel(l, regime);

/// The localized name of a tax mapping direction.
String taxDirectionLabel(AppLocalizations l, String direction) =>
    switch (direction) {
      'sales' => l.accDirectionSales,
      'purchase' => l.accDirectionPurchase,
      _ => direction,
    };

/// What an account mapping applies to: the company, a product family or a product.
String mappingScope(AppLocalizations l, PostingSetup setup, AccountMapping m) {
  if (m.productId != null) {
    final p = setup.products[m.productId];
    return '${l.product}: ${p == null ? m.productId : '${p.code} · ${p.name}'}';
  }
  if (m.productFamilyId != null) {
    final f = setup.families[m.productFamilyId];
    return '${l.productFamily}: ${f?.name ?? m.productFamilyId}';
  }
  return l.accCompanyWide;
}

/// Tags typed as a comma-separated list.
List<String> _tags(String text) => [
  for (final t in text.split(','))
    if (t.trim().isNotEmpty) t.trim(),
];

/// Everything the posting settings show, loaded together.
class PostingSetup {
  const PostingSetup({
    required this.settings,
    required this.roles,
    required this.mappings,
    required this.taxes,
    required this.accounts,
    required this.families,
    required this.products,
  });

  final AccountingSettings settings;
  final List<PostingRole> roles;
  final List<AccountMapping> mappings;
  final List<TaxMapping> taxes;
  final List<Account> accounts;
  final Map<String, ProductFamily> families;

  /// The products that have a mapping of their own, by id.
  final Map<String, Product> products;
}

final postingSetupProvider = FutureProvider.autoDispose<PostingSetup>((
  ref,
) async {
  final api = ref.watch(apiProvider);
  final client = api.accounting;
  final (settings, roles, mappings, taxes, accounts) = await (
    client.getSettings(),
    client.listRoles(),
    client.listMappings(),
    client.listTaxMappings(),
    ref.watch(accountRepositoryProvider).all(),
  ).wait;
  final productIds = {
    for (final m in mappings)
      if (m.productId != null) m.productId!,
  };
  final hasFamily = mappings.any((m) => m.productFamilyId != null);
  final families = hasFamily
      // Labels only: without access to products the overrides show the family id.
      ? await api.products.listFamilies().catchError(
          (Object _) => const <ProductFamily>[],
        )
      : const <ProductFamily>[];
  final products = await Future.wait([
    for (final id in productIds)
      api.products
          .getProduct(id: id)
          .then<Product?>((p) => p, onError: (_) => null),
  ]);
  return PostingSetup(
    settings: settings,
    roles: roles,
    mappings: mappings,
    taxes: taxes,
    accounts: accounts,
    families: {for (final f in families) f.id: f},
    products: {for (final p in products.nonNulls) p.id: p},
  );
});

/// Automatic posting (ADR 0129): the company switch, the accounts of the posting roles with the
/// overrides per product family and product, and the tax mappings. Changes need
/// `accounting.admin`.
class PostingPage extends ConsumerStatefulWidget {
  const PostingPage({super.key});

  @override
  ConsumerState<PostingPage> createState() => _PostingPageState();
}

class _PostingPageState extends ConsumerState<PostingPage> {
  bool _busy = false;

  bool get _canAdmin => (ref.read(meProvider).value?.permissions ?? const [])
      .contains('accounting.admin');

  Future<void> _run(Future<void> Function() action) async {
    setState(() => _busy = true);
    final ok = await runAction(context, action);
    if (!mounted) return;
    setState(() => _busy = false);
    if (ok) ref.invalidate(postingSetupProvider);
  }

  Future<void> _switch(bool on) => _run(
    () => ref
        .read(apiProvider)
        .accounting
        .putSettings(
          // Only the switch: the mode and lock date are left as they are now on the server, so a
          // change another administrator made since this page loaded is kept.
          body: AccountingSettingsInput(automaticPosting: on),
        ),
  );

  /// Gives a company that has nothing yet the generic chart, journals and mappings.
  Future<void> _setUp() async {
    SetupResult? done;
    await _run(() async {
      done = await ref.read(apiProvider).accounting.setup();
    });
    final d = done;
    if (d != null && mounted) {
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(
          content: Text(
            context.l10n.accSetupDone(d.accountsCreated, d.journalsCreated),
          ),
        ),
      );
    }
  }

  /// Shows what posting the earlier documents would post (a dry run), then posts them.
  Future<void> _backfill() async {
    final l = context.l10n;
    final accounting = ref.read(apiProvider).accounting;
    BackfillReport? preview;
    setState(() => _busy = true);
    final ok = await runAction(context, () async {
      preview = await accounting.backfill(
        body: const BackfillInput(dryRun: true),
      );
    });
    if (!mounted) return;
    setState(() => _busy = false);
    final p = preview;
    if (!ok || p == null) return;
    if (p.kinds.isEmpty && p.blocked.isEmpty) {
      ScaffoldMessenger.of(context)
          .showSnackBar(SnackBar(content: Text(l.accBackfillNothing)));
      return;
    }
    final go = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        scrollable: true,
        title: Text(l.accBackfill),
        content: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(
              p.kinds.isEmpty
                  ? l.accBackfillNothing
                  : l.accBackfillPreview(p.entries),
            ),
            const SizedBox(height: 8),
            for (final k in p.kinds)
              Text('${l.accBackfillKind(k.sourceType)}: ${k.documents}'),
            ..._blocked(l, p),
          ],
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(context).pop(false),
            child: Text(l.cancel),
          ),
          if (p.kinds.isNotEmpty)
            TutorialTarget(
              id: 'acc-backfill-run',
              child: FilledButton(
                key: const ValueKey('acc-backfill-run'),
                onPressed: () => Navigator.of(context).pop(true),
                child: Text(l.accBackfillRun),
              ),
            ),
        ],
      ),
    );
    if (go != true || !mounted) return;
    BackfillReport? done;
    await _run(() async {
      done = await accounting.backfill(
        body: const BackfillInput(dryRun: false),
      );
    });
    final d = done;
    if (d == null || !mounted) return;
    if (d.blocked.isEmpty) {
      ScaffoldMessenger.of(context)
          .showSnackBar(SnackBar(content: Text(l.accBackfillDone(d.entries))));
      return;
    }
    // What the run itself left out can be more than the preview said.
    await showDialog<void>(
      context: context,
      builder: (context) => AlertDialog(
        scrollable: true,
        title: Text(l.accBackfill),
        content: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [Text(l.accBackfillDone(d.entries)), ..._blocked(l, d)],
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(context).pop(),
            child: Text(l.close),
          ),
        ],
      ),
    );
  }

  /// What a backfill leaves out, to be booked by hand.
  List<Widget> _blocked(AppLocalizations l, BackfillReport report) => [
    if (report.blocked.isNotEmpty) ...[
      const SizedBox(height: 8),
      Text(l.accBackfillBlocked),
      const SizedBox(height: 8),
      for (final b in report.blocked)
        Text('${l.accBackfillKind(b.sourceType)}: ${b.label} (${b.blockedBy})'),
    ],
  ];

  Future<void> _editMapping(
    PostingSetup setup, {
    AccountMapping? mapping,
    PostingRole? role,
  }) async {
    final saved = await showDialog<bool>(
      context: context,
      builder: (_) =>
          _AccountMappingDialog(setup: setup, mapping: mapping, role: role),
    );
    if (saved == true && mounted) ref.invalidate(postingSetupProvider);
  }

  Future<void> _editTax(PostingSetup setup, {TaxMapping? tax}) async {
    final saved = await showDialog<bool>(
      context: context,
      builder: (_) => _TaxMappingDialog(setup: setup, tax: tax),
    );
    if (saved == true && mounted) ref.invalidate(postingSetupProvider);
  }

  Future<bool> _confirmRemove() async {
    final l = context.l10n;
    final sure = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        content: Text(l.accRemoveMappingConfirm),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(context).pop(false),
            child: Text(l.cancel),
          ),
          FilledButton(
            key: const ValueKey('acc-mapping-remove-confirm'),
            onPressed: () => Navigator.of(context).pop(true),
            child: Text(l.remove),
          ),
        ],
      ),
    );
    return sure == true && mounted;
  }

  Future<void> _removeMapping(AccountMapping m) async {
    if (!await _confirmRemove()) return;
    await _run(
      () => ref
          .read(apiProvider)
          .accounting
          .deleteMapping(id: m.id, version: m.version),
    );
  }

  Future<void> _removeTax(TaxMapping t) async {
    if (!await _confirmRemove()) return;
    await _run(
      () => ref
          .read(apiProvider)
          .accounting
          .deleteTaxMapping(id: t.id, version: t.version),
    );
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final async = ref.watch(postingSetupProvider);
    return async.when(
      loading: () => const Center(child: CircularProgressIndicator()),
      error: (e, _) => Center(
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            Text(errorMessage(e)),
            const SizedBox(height: 8),
            OutlinedButton(
              onPressed: () => ref.invalidate(postingSetupProvider),
              child: Text(l.retry),
            ),
          ],
        ),
      ),
      data: (setup) => _body(context, setup),
    );
  }

  Widget _body(BuildContext context, PostingSetup setup) {
    final l = context.l10n;
    final admin = _canAdmin && !_busy;
    final theme = Theme.of(context);
    final byRole = <String, List<AccountMapping>>{};
    for (final m in setup.mappings) {
      byRole.putIfAbsent(m.role, () => []).add(m);
    }
    final taxes = [...setup.taxes]
      ..sort(
        (a, b) => switch (a.direction.compareTo(b.direction)) {
          0 => switch (a.vatRegime.compareTo(b.vatRegime)) {
            0 => (num.tryParse(a.vatRate) ?? 0).compareTo(
              num.tryParse(b.vatRate) ?? 0,
            ),
            final c => c,
          },
          final c => c,
        },
      );
    Widget heading(String text, {Widget? action}) => Padding(
      padding: const EdgeInsets.fromLTRB(0, 24, 0, 8),
      child: Row(
        children: [
          Expanded(child: Text(text, style: theme.textTheme.titleMedium)),
          ?action,
        ],
      ),
    );
    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        if (_busy) const LinearProgressIndicator(),
        if (setup.mappings.isEmpty)
          Card(
            child: ListTile(
              title: Text(l.accSetupTitle),
              subtitle: Text(l.accSetupHint),
              trailing: TutorialTarget(
                id: 'acc-setup',
                child: FilledButton(
                  key: const ValueKey('acc-setup'),
                  onPressed: admin ? _setUp : null,
                  child: Text(l.accSetupRun),
                ),
              ),
            ),
          ),
        TutorialTarget(
          id: 'acc-automatic-posting',
          child: SwitchListTile(
            key: const ValueKey('acc-automatic-posting'),
            contentPadding: EdgeInsets.zero,
            title: Text(l.accAutomaticPosting),
            subtitle: Text(l.accAutomaticPostingHint),
            value: setup.settings.automaticPosting,
            onChanged: admin ? (v) => _switch(v) : null,
          ),
        ),
        if (setup.settings.automaticPosting)
          ListTile(
            contentPadding: EdgeInsets.zero,
            title: Text(l.accBackfill),
            subtitle: Text(l.accBackfillHint),
            trailing: TutorialTarget(
              id: 'acc-backfill',
              child: OutlinedButton(
                key: const ValueKey('acc-backfill'),
                onPressed: admin ? _backfill : null,
                child: Text(l.accBackfillRun),
              ),
            ),
          ),
        heading(
          l.accAccountMappings,
          action: admin
              ? TextButton.icon(
                  key: const ValueKey('acc-mapping-add'),
                  icon: const Icon(Icons.add),
                  label: Text(l.accAddOverride),
                  onPressed: () => _editMapping(setup),
                )
              : null,
        ),
        for (final role in setup.roles) ...[
          () {
            final mappings = byRole[role.code] ?? const <AccountMapping>[];
            final company = mappings
                .where((m) => m.productId == null && m.productFamilyId == null)
                .firstOrNull;
            return ListTile(
              key: ValueKey('acc-role-${role.code}'),
              contentPadding: EdgeInsets.zero,
              title: Text(role.description),
              subtitle: Text(role.code),
              trailing: Text(
                company == null
                    ? l.accNoAccount
                    : '${company.accountCode}  ${company.accountName}',
                style: company == null
                    ? TextStyle(color: theme.colorScheme.error)
                    : null,
              ),
              onTap: admin
                  ? () => _editMapping(setup, mapping: company, role: role)
                  : null,
            );
          }(),
          for (final m in byRole[role.code] ?? const <AccountMapping>[])
            if (m.productId != null || m.productFamilyId != null)
              ListTile(
                key: ValueKey('acc-mapping-${m.id}'),
                contentPadding: const EdgeInsets.only(left: 24),
                dense: true,
                title: Text(mappingScope(l, setup, m)),
                subtitle: Text('${m.accountCode}  ${m.accountName}'),
                onTap: admin
                    ? () => _editMapping(setup, mapping: m, role: role)
                    : null,
                trailing: admin
                    ? IconButton(
                        tooltip: l.remove,
                        icon: const Icon(Icons.delete_outline),
                        onPressed: () => _removeMapping(m),
                      )
                    : null,
              ),
        ],
        heading(
          l.accTaxMappings,
          action: admin
              ? TextButton.icon(
                  key: const ValueKey('acc-tax-add'),
                  icon: const Icon(Icons.add),
                  label: Text(l.add),
                  onPressed: () => _editTax(setup),
                )
              : null,
        ),
        for (final t in taxes)
          ListTile(
            key: ValueKey('acc-tax-${t.id}'),
            contentPadding: EdgeInsets.zero,
            title: Text(
              '${taxDirectionLabel(l, t.direction)} · '
              '${_regimeOf(l, t.direction, t.vatRegime)} · ${t.vatRate}%',
            ),
            subtitle: Text(
              [
                switch (setup.accounts.where((a) => a.id == t.accountId)) {
                  final found when found.isNotEmpty =>
                    '${found.first.code}  ${found.first.name}',
                  _ => l.accNoAccount,
                },
                for (final a in setup.accounts)
                  if (a.id == t.dueAccountId)
                    '${l.accVatDueAccount}: ${a.code}  ${a.name}',
                if (t.taxCode.isNotEmpty) t.taxCode,
              ].join(' · '),
            ),
            onTap: admin ? () => _editTax(setup, tax: t) : null,
            trailing: admin
                ? IconButton(
                    tooltip: l.remove,
                    icon: const Icon(Icons.delete_outline),
                    onPressed: () => _removeTax(t),
                  )
                : null,
          ),
      ],
    );
  }
}

/// The scope of a new account mapping.
enum _Scope { company, family, product }

/// Sets the account of a posting role, for the company or, for a new override, a product family
/// or a product. The role and scope of a mapping that exists are kept; only its account changes.
class _AccountMappingDialog extends ConsumerStatefulWidget {
  const _AccountMappingDialog({required this.setup, this.mapping, this.role});
  final PostingSetup setup;
  final AccountMapping? mapping;

  /// The role of the company mapping being set; null for a new override.
  final PostingRole? role;

  @override
  ConsumerState<_AccountMappingDialog> createState() =>
      _AccountMappingDialogState();
}

class _AccountMappingDialogState extends ConsumerState<_AccountMappingDialog> {
  final _accountFocus = FocusNode();
  late String? _role = widget.mapping?.role ?? widget.role?.code;
  late _Scope _scope = widget.role != null || widget.mapping != null
      ? _Scope.company
      : _Scope.product;
  late Account? _account = widget.setup.accounts
      .where((a) => a.id == widget.mapping?.accountId)
      .firstOrNull;
  String? _familyId;
  Product? _product;
  bool _saving = false;

  /// A new override: the role and what it applies to are picked here.
  bool get _isOverride => widget.mapping == null && widget.role == null;

  @override
  void dispose() {
    _accountFocus.dispose();
    super.dispose();
  }

  bool get _complete =>
      _role != null &&
      _account != null &&
      (!_isOverride ||
          (_scope == _Scope.family && _familyId != null) ||
          (_scope == _Scope.product && _product != null));

  Future<void> _save() async {
    if (!_complete) return;
    setState(() => _saving = true);
    final client = ref.read(apiProvider).accounting;
    final m = widget.mapping;
    final input = AccountMappingInput(
      role: _role!,
      accountId: _account!.id,
      productFamilyId:
          m?.productFamilyId ?? (_scope == _Scope.family ? _familyId : null),
      productId:
          m?.productId ?? (_scope == _Scope.product ? _product?.id : null),
      version: m?.version,
    );
    final ok = await runAction(
      context,
      () => m == null
          ? client.createMapping(body: input)
          : client.updateMapping(id: m.id, body: input),
    );
    if (!mounted) return;
    setState(() => _saving = false);
    if (ok) Navigator.of(context).pop(true);
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final roles = widget.setup.roles;
    final role = roles.where((r) => r.code == _role).firstOrNull;
    return AlertDialog(
      title: Text(role?.description ?? l.accAddOverride),
      content: SizedBox(
        width: 460,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: [
            if (_isOverride) ...[
              DropdownButtonFormField<String>(
                key: const ValueKey('acc-mapping-role'),
                initialValue: _role,
                decoration: InputDecoration(labelText: l.accRole),
                items: [
                  for (final r in roles)
                    if (r.perProduct)
                      DropdownMenuItem(
                        value: r.code,
                        child: Text(r.description),
                      ),
                ],
                onChanged: (v) => setState(() => _role = v),
              ),
              const SizedBox(height: 12),
              SegmentedButton<_Scope>(
                key: const ValueKey('acc-mapping-scope'),
                showSelectedIcon: false,
                segments: [
                  ButtonSegment(value: _Scope.product, label: Text(l.product)),
                  ButtonSegment(
                    value: _Scope.family,
                    label: Text(l.productFamily),
                  ),
                ],
                selected: {_scope},
                onSelectionChanged: (v) => setState(() => _scope = v.first),
              ),
              const SizedBox(height: 12),
              if (_scope == _Scope.product)
                SearchPicker<Product>(
                  key: const ValueKey('acc-mapping-product'),
                  label: l.product,
                  display: (p) => '${p.code} · ${p.name}',
                  search: (q) async =>
                      (await ref
                              .read(apiProvider)
                              .products
                              .listProducts(q: q, limit: 20))
                          .items,
                  // The field shows the product that will be saved: it comes back when the
                  // scope does, and typing over it drops it until another is picked.
                  initial: _product,
                  onTextChanged: (text) {
                    final p = _product;
                    if (p != null && text != '${p.code} · ${p.name}') {
                      setState(() => _product = null);
                    }
                  },
                  onSelected: (p) => setState(() => _product = p),
                )
              else
                _FamilyField(
                  value: _familyId,
                  onChanged: (v) => setState(() => _familyId = v),
                ),
            ] else
              Text(
                widget.mapping == null
                    ? l.accCompanyWide
                    : mappingScope(l, widget.setup, widget.mapping!),
              ),
            const SizedBox(height: 12),
            AccountField(
              key: const ValueKey('acc-mapping-account'),
              accounts: widget.setup.accounts,
              initial: _account,
              focusNode: _accountFocus,
              label: l.accAccount,
              onSelected: (a) => setState(() => _account = a),
            ),
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: _saving ? null : () => Navigator.of(context).pop(false),
          child: Text(l.cancel),
        ),
        FilledButton(
          key: const ValueKey('acc-mapping-save'),
          onPressed: _saving || !_complete ? null : _save,
          child: Text(l.save),
        ),
      ],
    );
  }
}

/// Picks a product family from the families of the company.
class _FamilyField extends ConsumerWidget {
  const _FamilyField({required this.value, required this.onChanged});
  final String? value;
  final ValueChanged<String?> onChanged;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = context.l10n;
    final families = ref.watch(_familiesProvider).value ?? const [];
    return DropdownButtonFormField<String>(
      key: const ValueKey('acc-mapping-family'),
      initialValue: value,
      decoration: InputDecoration(labelText: l.productFamily),
      items: [
        for (final f in families)
          if (f.active)
            DropdownMenuItem(value: f.id, child: Text('${f.code} · ${f.name}')),
      ],
      onChanged: onChanged,
    );
  }
}

final _familiesProvider = FutureProvider.autoDispose<List<ProductFamily>>(
  (ref) => ref.watch(apiProvider).products.listFamilies(),
);

/// Adds or changes a tax mapping. The direction, regime and rate of a mapping that exists are
/// kept; its account, tax code and tags change.
class _TaxMappingDialog extends ConsumerStatefulWidget {
  const _TaxMappingDialog({required this.setup, this.tax});
  final PostingSetup setup;
  final TaxMapping? tax;

  @override
  ConsumerState<_TaxMappingDialog> createState() => _TaxMappingDialogState();
}

class _TaxMappingDialogState extends ConsumerState<_TaxMappingDialog> {
  final _accountFocus = FocusNode();
  final _dueFocus = FocusNode();
  late String _direction = widget.tax?.direction ?? 'sales';
  late String _regime = widget.tax?.vatRegime ?? 'domestic';
  late final _rate = TextEditingController(text: widget.tax?.vatRate ?? '');
  late final _code = TextEditingController(text: widget.tax?.taxCode ?? '');
  late final _baseTags = TextEditingController(
    text: widget.tax?.baseTags.join(', ') ?? '',
  );
  late final _taxTags = TextEditingController(
    text: widget.tax?.taxTags.join(', ') ?? '',
  );
  late final _dueTags = TextEditingController(
    text: widget.tax?.dueTags.join(', ') ?? '',
  );
  late Account? _account = widget.setup.accounts
      .where((a) => a.id == widget.tax?.accountId)
      .firstOrNull;
  late Account? _dueAccount = widget.setup.accounts
      .where((a) => a.id == widget.tax?.dueAccountId)
      .firstOrNull;

  /// A purchase the supplier charges no VAT on, so that the company owes it itself.
  bool get _reverseCharge =>
      _direction == 'purchase' &&
      _regime != 'domestic' &&
      (num.tryParse(_rate.text.trim().replaceAll(',', '.')) ?? 0) > 0;
  bool _saving = false;

  @override
  void dispose() {
    _accountFocus.dispose();
    _dueFocus.dispose();
    _dueTags.dispose();
    _rate.dispose();
    _code.dispose();
    _baseTags.dispose();
    _taxTags.dispose();
    super.dispose();
  }

  Future<void> _save() async {
    final rate = _rate.text.trim().replaceAll(',', '.');
    if (rate.isEmpty || num.tryParse(rate) == null) return;
    setState(() => _saving = true);
    final client = ref.read(apiProvider).accounting;
    final t = widget.tax;
    final input = TaxMappingInput(
      direction: _direction,
      vatRegime: _regime,
      vatRate: rate,
      accountId: _account?.id,
      dueAccountId: _reverseCharge ? _dueAccount?.id : null,
      taxCode: _code.text.trim(),
      baseTags: _tags(_baseTags.text),
      taxTags: _tags(_taxTags.text),
      dueTags: _reverseCharge ? _tags(_dueTags.text) : const [],
      version: t?.version,
    );
    final ok = await runAction(
      context,
      () => t == null
          ? client.createTaxMapping(body: input)
          : client.updateTaxMapping(id: t.id, body: input),
    );
    if (!mounted) return;
    setState(() => _saving = false);
    if (ok) Navigator.of(context).pop(true);
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final fixed = widget.tax != null;
    return AlertDialog(
      title: Text(fixed ? l.accTaxMappings : l.accNewTaxMapping),
      content: SizedBox(
        width: 460,
        child: SingleChildScrollView(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              DropdownButtonFormField<String>(
                key: const ValueKey('acc-tax-direction'),
                initialValue: _direction,
                decoration: InputDecoration(labelText: l.accDirection),
                items: [
                  for (final d in const ['sales', 'purchase'])
                    DropdownMenuItem(
                      value: d,
                      child: Text(taxDirectionLabel(l, d)),
                    ),
                ],
                onChanged: fixed
                    ? null
                    : (v) => setState(() => _direction = v!),
              ),
              DropdownButtonFormField<String>(
                key: const ValueKey('acc-tax-regime'),
                initialValue: _regime,
                isExpanded: true,
                decoration: InputDecoration(labelText: l.vatRegime),
                items: [
                  for (final r in vatRegimes)
                    DropdownMenuItem(
                      value: r,
                      child: Text(_regimeOf(l, _direction, r)),
                    ),
                ],
                onChanged: fixed ? null : (v) => setState(() => _regime = v!),
              ),
              TextField(
                key: const ValueKey('acc-tax-rate'),
                controller: _rate,
                enabled: !fixed,
                onChanged: (_) => setState(() {}),
                keyboardType: const TextInputType.numberWithOptions(
                  decimal: true,
                ),
                decoration: InputDecoration(
                  labelText: l.accVatRate,
                  suffixText: '%',
                ),
              ),
              const SizedBox(height: 12),
              AccountField(
                key: const ValueKey('acc-tax-account'),
                accounts: widget.setup.accounts,
                initial: _account,
                focusNode: _accountFocus,
                label: _reverseCharge ? l.accVatDeductible : l.accAccount,
                onSelected: (a) => setState(() => _account = a),
              ),
              if (_reverseCharge)
                AccountField(
                  key: const ValueKey('acc-tax-due-account'),
                  accounts: widget.setup.accounts,
                  initial: _dueAccount,
                  focusNode: _dueFocus,
                  label: l.accVatDueAccount,
                  onSelected: (a) => setState(() => _dueAccount = a),
                ),
              TextField(
                key: const ValueKey('acc-tax-code'),
                controller: _code,
                decoration: InputDecoration(labelText: l.accTaxCode),
              ),
              TextField(
                key: const ValueKey('acc-tax-base-tags'),
                controller: _baseTags,
                decoration: InputDecoration(
                  labelText: l.accBaseTags,
                  helperText: l.accTagsHint,
                ),
              ),
              TextField(
                key: const ValueKey('acc-tax-tags'),
                controller: _taxTags,
                decoration: InputDecoration(
                  labelText: l.accTaxTags,
                  helperText: l.accTagsHint,
                ),
              ),
              if (_reverseCharge)
                TextField(
                  key: const ValueKey('acc-tax-due-tags'),
                  controller: _dueTags,
                  decoration: InputDecoration(
                    labelText: l.accDueTags,
                    helperText: l.accTagsHint,
                  ),
                ),
            ],
          ),
        ),
      ),
      actions: [
        TextButton(
          onPressed: _saving ? null : () => Navigator.of(context).pop(false),
          child: Text(l.cancel),
        ),
        FilledButton(
          key: const ValueKey('acc-tax-save'),
          onPressed: _saving ? null : _save,
          child: Text(l.save),
        ),
      ],
    );
  }
}
