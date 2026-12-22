import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import 'einvoice_sending.dart';

/// Shows the settings on top of the document that needs them.
Future<void> showEinvoiceSettings(BuildContext context) => showDialog<void>(
  context: context,
  builder: (context) => AlertDialog(
    content: const SizedBox(
      width: 640,
      height: 600,
      child: EinvoiceSettingsPage(),
    ),
    actions: [
      TextButton(
        onPressed: () => Navigator.of(context).pop(),
        child: Text(MaterialLocalizations.of(context).closeButtonLabel),
      ),
    ],
  ),
);

/// The e-invoicing segment of Finance: the company's Peppol address, how domestic lines without
/// VAT are treated, whether posting waits for a complete electronic invoice, and the unit codes.
class EinvoiceSettingsPage extends ConsumerStatefulWidget {
  const EinvoiceSettingsPage({super.key});

  @override
  ConsumerState<EinvoiceSettingsPage> createState() =>
      _EinvoiceSettingsPageState();
}

class _EinvoiceSettingsPageState extends ConsumerState<EinvoiceSettingsPage> {
  final _address = TextEditingController();
  final _reason = TextEditingController();
  final _iban = TextEditingController();
  EinvoiceSettings? _settings;
  List<Uom> _units = const [];
  bool _required = false;
  String _category = '';
  bool _busy = false;
  String? _error;

  @override
  void initState() {
    super.initState();
    _load();
  }

  @override
  void dispose() {
    _address.dispose();
    _reason.dispose();
    _iban.dispose();
    super.dispose();
  }

  void _apply(EinvoiceSettings s) {
    _settings = s;
    _address.text = s.peppolId;
    _reason.text = s.zeroVatReason;
    _iban.text = s.iban ?? '';
    _required = s.requiredToPost;
    _category = s.zeroVatCategory ?? '';
  }

  Future<void> _run(Future<void> Function() action) async {
    setState(() {
      _busy = true;
      _error = null;
    });
    try {
      await action();
    } catch (error) {
      _error = errorMessage(error);
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  Future<void> _load() => _run(() async {
    final client = ref.read(apiProvider).einvoicing;
    final (settings, units) = await (
      client.getEinvoiceSettings(),
      client.listEinvoiceUnits(),
    ).wait;
    _apply(settings);
    _units = units;
  });

  Future<void> _save() => _run(() async {
    final saved = await ref
        .read(apiProvider)
        .einvoicing
        .updateEinvoiceSettings(
          body: UpdateEinvoiceSettingsInput(
            requiredToPost: _required,
            peppolId: _address.text.trim(),
            zeroVatCategory: _category,
            zeroVatReason: _reason.text.trim(),
            // Sent only when it was changed, so an old one that is not valid does not block the rest.
            iban: _iban.text.trim() == (_settings?.iban ?? '')
                ? null
                : _iban.text.trim(),
          ),
        );
    _apply(saved);
    if (!mounted) return;
    ScaffoldMessenger.of(context)
        .showSnackBar(SnackBar(content: Text(context.l10n.finSettingsSaved)));
  });

  Future<void> _saveUnit(Uom unit, String code) => _run(() async {
    final saved = await ref
        .read(apiProvider)
        .einvoicing
        .setEinvoiceUnit(
          body: EinvoiceUnitInput(code: unit.code, uneceCode: code.trim()),
        );
    _units = [for (final u in _units) u.code == saved.code ? saved : u];
  });

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final theme = Theme.of(context);
    final settings = _settings;
    if (settings == null) {
      return Center(
        child: _error == null
            ? const CircularProgressIndicator()
            : Column(
                mainAxisSize: MainAxisSize.min,
                children: [
                  Text(_error!),
                  TextButton(onPressed: _load, child: Text(l.retry)),
                ],
              ),
      );
    }
    const gap = SizedBox(height: 12);
    final address = settings.effectivePeppolId;
    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        Text(l.eiSettings, style: theme.textTheme.headlineSmall),
        gap,
        if (_busy) const LinearProgressIndicator(),
        if (_error != null)
          Text(
            _error!,
            key: const ValueKey('einvoice-settings-error'),
            style: TextStyle(color: theme.colorScheme.error),
          ),
        Align(
          alignment: AlignmentDirectional.centerStart,
          child: ConstrainedBox(
            constraints: const BoxConstraints(maxWidth: 560),
            child: Column(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                SwitchListTile(
                  key: const ValueKey('einvoice-required'),
                  contentPadding: EdgeInsets.zero,
                  title: Text(l.eiRequiredToPost),
                  subtitle: Text(l.eiRequiredHelp),
                  value: _required,
                  onChanged: _busy
                      ? null
                      : (v) => setState(() => _required = v),
                ),
                gap,
                TextField(
                  key: const ValueKey('einvoice-address'),
                  controller: _address,
                  enabled: !_busy,
                  decoration: InputDecoration(
                    labelText: l.eiOwnAddress,
                    helperText: address == null
                        ? l.eiAddressNone
                        : l.eiAddressInUse(address),
                    helperMaxLines: 3,
                  ),
                ),
                gap,
                TextField(
                  key: const ValueKey('einvoice-iban'),
                  controller: _iban,
                  enabled: !_busy,
                  autocorrect: false,
                  textCapitalization: TextCapitalization.characters,
                  decoration: InputDecoration(
                    labelText: l.eiIban,
                    helperText: l.eiIbanHelp,
                    helperMaxLines: 3,
                  ),
                ),
                gap,
                DropdownButtonFormField<String>(
                  key: ValueKey(('einvoice-zero', settings.updatedAt)),
                  isExpanded: true,
                  initialValue: _category,
                  decoration: InputDecoration(labelText: l.eiZeroVat),
                  items: [
                    DropdownMenuItem(value: '', child: Text(l.eiZeroUndecided)),
                    DropdownMenuItem(value: 'Z', child: Text(l.eiZeroRated)),
                    DropdownMenuItem(value: 'E', child: Text(l.eiZeroExempt)),
                  ],
                  onChanged: _busy
                      ? null
                      : (v) => setState(() => _category = v ?? ''),
                ),
                if (_category == 'E') ...[
                  gap,
                  TextField(
                    key: const ValueKey('einvoice-zero-reason'),
                    controller: _reason,
                    enabled: !_busy,
                    maxLength: 200,
                    decoration: InputDecoration(labelText: l.eiZeroReason),
                  ),
                ],
                const SizedBox(height: 16),
                FilledButton(
                  key: const ValueKey('einvoice-save'),
                  onPressed: _busy ? null : _save,
                  child: Text(l.save),
                ),
                const SizedBox(height: 32),
                const EinvoiceConnectionForm(),
                const SizedBox(height: 32),
                Text(l.eiUnits, style: theme.textTheme.titleMedium),
                const SizedBox(height: 4),
                Text(l.eiUnitsHelp),
                for (final unit in _units)
                  _UnitCode(
                    key: ValueKey(('einvoice-unit', unit.code)),
                    unit: unit,
                    enabled: !_busy,
                    onSave: (code) => _saveUnit(unit, code),
                  ),
              ],
            ),
          ),
        ),
      ],
    );
  }
}

/// One unit with the field for its code. The save button appears once the code is changed.
class _UnitCode extends StatefulWidget {
  const _UnitCode({
    super.key,
    required this.unit,
    required this.enabled,
    required this.onSave,
  });

  final Uom unit;
  final bool enabled;
  final Future<void> Function(String code) onSave;

  @override
  State<_UnitCode> createState() => _UnitCodeState();
}

class _UnitCodeState extends State<_UnitCode> {
  late final _code = TextEditingController(text: widget.unit.uneceCode);

  @override
  void dispose() {
    _code.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final unit = widget.unit;
    final changed = _code.text.trim().toUpperCase() != (unit.uneceCode ?? '');
    return Padding(
      padding: const EdgeInsets.only(top: 8),
      child: Row(
        children: [
          Expanded(
            child: Text(
              unit.name == unit.code
                  ? unit.code
                  : '${unit.code} · ${unit.name}',
            ),
          ),
          SizedBox(
            width: 110,
            child: TextField(
              key: ValueKey('einvoice-unit-${unit.code}'),
              controller: _code,
              enabled: widget.enabled,
              textCapitalization: TextCapitalization.characters,
              decoration: const InputDecoration(isDense: true),
              onChanged: (_) => setState(() {}),
              onSubmitted: changed ? widget.onSave : null,
            ),
          ),
          SizedBox(
            width: 48,
            child: changed
                ? IconButton(
                    key: ValueKey('einvoice-unit-save-${unit.code}'),
                    tooltip: context.l10n.save,
                    onPressed: widget.enabled
                        ? () => widget.onSave(_code.text)
                        : null,
                    icon: const Icon(Icons.check),
                  )
                : null,
          ),
        ],
      ),
    );
  }
}
