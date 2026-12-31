import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/api.dart';
import '../../shared/decimal_field.dart';
import '../../shared/format.dart';
import '../../shared/power_grid_field.dart';
import 'baseline_logic.dart';
import '../../shared/search_picker.dart';
import '../../l10n/l10n.dart';
import '../../shared/app_icons.dart';
import '../tutorial/targets.dart';

final _customerCountryProvider = FutureProvider.autoDispose
    .family<String, String>(
      (ref, id) async =>
          (await ref.watch(apiProvider).crm.getCustomer(id: id)).countryCode,
    );

/// Create or edit an opportunity. Returns the saved opportunity, or null when cancelled.
Future<Opportunity?> showOpportunityForm(
  BuildContext context, {
  Opportunity? opportunity,
}) => showDialog<Opportunity>(
  context: context,
  builder: (_) => OpportunityForm(opportunity: opportunity),
);

class OpportunityForm extends ConsumerStatefulWidget {
  const OpportunityForm({super.key, this.opportunity});
  final Opportunity? opportunity;

  @override
  ConsumerState<OpportunityForm> createState() => _OpportunityFormState();
}

class _OpportunityFormState extends ConsumerState<OpportunityForm> {
  late final o = widget.opportunity;
  late final _title = TextEditingController(text: o?.title);
  late final _value = DecimalInputController(
    text: editableDecimal(o?.expectedValue),
    scale: 2,
  );
  late final _probability = TextEditingController(
    text: o == null ? '' : '${o!.probability}',
  );
  late final _notes = TextEditingController(text: o?.notes);
  late final _buildingYear = TextEditingController(
    text: o?.buildingConstructionYear?.toString(),
  );
  late String? _customerId = o?.customerId;
  late String? _customerLabel = o?.customerName;
  late DateTime? _close = o?.expectedClose;
  late String? _gridId = o?.powerGridId;

  /// ISO country picked with a new customer; an existing opportunity's comes from its customer.
  String? _pickedCountry;
  String? _error;

  /// A save is under way: a second click must not create a second opportunity.
  bool _saving = false;

  @override
  void dispose() {
    _title.dispose();
    _value.dispose();
    _probability.dispose();
    _notes.dispose();
    _buildingYear.dispose();
    super.dispose();
  }

  Future<void> _save() async {
    if (_saving) return;
    final value = _value.text.trim().isEmpty ? '0' : _value.decimal;
    final probability = _probability.text.trim().isEmpty
        ? null
        : int.tryParse(_probability.text.trim());
    final yearText = _buildingYear.text.trim();
    final buildingYear = yearText.isEmpty ? null : int.tryParse(yearText);
    if (_title.text.trim().isEmpty || _customerId == null || value == null) {
      setState(() => _error = context.l10n.titleCustomerValueRequired);
      return;
    }
    if (yearText.isNotEmpty &&
        (buildingYear == null || buildingYear < 800 || buildingYear > 2200)) {
      setState(() => _error = context.l10n.buildingConstructionYearError);
      return;
    }
    final grid = powerGridInput(stored: o?.powerGridId, chosen: _gridId);
    final body = OpportunityInput(
      title: _title.text.trim(),
      customerId: _customerId!,
      expectedValue: value,
      probability: probability,
      expectedClose: _close,
      notes: _notes.text,
      buildingConstructionYear: buildingYear,
      clearBuildingConstructionYear:
          o != null &&
              buildingYear == null &&
              o!.buildingConstructionYear != null
          ? true
          : null,
      powerGridId: grid.id,
      clearPowerGrid: grid.clear,
      expectedVersion: o?.version,
    );
    setState(() => _saving = true);
    try {
      final crm = ref.read(apiProvider).crm;
      final saved = o == null
          ? await crm.createOpportunity(body: body)
          : await crm.updateOpportunity(id: o!.id, body: body);
      if (mounted) Navigator.pop(context, saved);
    } catch (e) {
      // The dialog may have been closed while the request was under way.
      if (mounted) {
        setState(() {
          _error = errorMessage(e);
          _saving = false;
        });
      }
    }
  }

  @override
  Widget build(BuildContext context) {
    // The country of the customer decides which grids are on offer.
    final country =
        _pickedCountry ??
        (o == null
            ? ''
            : ref.watch(_customerCountryProvider(o!.customerId)).value ?? '');
    const gap = SizedBox(height: 12, width: 12);
    return AlertDialog(
      title: Text(o == null ? context.l10n.newOpportunity : o!.number),
      content: SizedBox(
        width: 520,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            TextField(
              controller: _title,
              decoration: InputDecoration(labelText: context.l10n.title),
            ),
            gap,
            if (o == null)
              SearchPicker<Customer>(
                label: context.l10n.customer,
                display: (c) => '${c.code} · ${c.name}',
                search: (q) async =>
                    (await ref
                            .read(apiProvider)
                            .crm
                            .listCustomers(q: q, limit: 20))
                        .items,
                onSelected: (c) => setState(() {
                  _customerId = c.id;
                  _customerLabel = c.name;
                  _pickedCountry = c.countryCode;
                  // A grid belongs to the country of the customer.
                  _gridId = null;
                }),
              )
            else
              Align(
                alignment: Alignment.centerLeft,
                child: Text(context.l10n.customerNamed(_customerLabel ?? '')),
              ),
            gap,
            Row(
              children: [
                Expanded(
                  child: DecimalField(
                    controller: _value,
                    decoration: InputDecoration(
                      labelText: context.l10n.expectedValueEur,
                    ),
                  ),
                ),
                gap,
                SizedBox(
                  width: 140,
                  child: TextField(
                    controller: _probability,
                    decoration: InputDecoration(
                      labelText: context.l10n.probabilityPercent,
                      hintText: context.l10n.byStage,
                    ),
                  ),
                ),
              ],
            ),
            gap,
            ListTile(
              contentPadding: EdgeInsets.zero,
              title: Text(
                _close == null
                    ? context.l10n.noExpectedClose
                    : context.l10n.expectedCloseDate(date(_close)),
              ),
              trailing: const Icon(AppIcons.calendarToday),
              onTap: () async {
                final d = await showDatePicker(
                  context: context,
                  initialDate: _close ?? DateTime.now(),
                  firstDate: DateTime(2000),
                  lastDate: DateTime(2100),
                );
                if (d != null) setState(() => _close = d);
              },
            ),
            Align(
              alignment: Alignment.centerLeft,
              child: PowerGridField(
                minGrids: 1,
                country: country,
                selectedId: _gridId,
                onChanged: (id) => setState(() => _gridId = id),
              ),
            ),
            gap,
            TextField(
              key: const ValueKey('opportunity-building-year'),
              controller: _buildingYear,
              keyboardType: TextInputType.number,
              decoration: InputDecoration(
                labelText: context.l10n.buildingConstructionYear,
                hintText: context.l10n.buildingConstructionYearHint,
              ),
            ),
            gap,
            TextField(
              controller: _notes,
              maxLines: 3,
              decoration: InputDecoration(labelText: context.l10n.notes),
            ),
            if (_error != null) ...[
              gap,
              Text(
                _error!,
                style: TextStyle(color: Theme.of(context).colorScheme.error),
              ),
            ],
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(context),
          child: Text(context.l10n.cancel),
        ),
        TutorialTarget(
          id: 'opportunity-save',
          child: FilledButton(
            onPressed: _saving ? null : _save,
            child: Text(context.l10n.save),
          ),
        ),
      ],
    );
  }
}
