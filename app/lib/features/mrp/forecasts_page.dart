import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:intl/intl.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/app_icons.dart';
import '../../shared/format.dart';
import '../../shared/search_picker.dart';
import '../tutorial/targets.dart';

/// How many forecasts a page holds.
const forecastPageSize = 100;

/// The most periods the server takes at once.
const _maxPeriods = 60;

/// `January 2027` for a whole month, else the first and the last day.
String forecastPeriod(DateTime start, DateTime end, String locale) {
  final month =
      start.day == 1 &&
      start.year == end.year &&
      start.month == end.month &&
      end.day == DateTime.utc(end.year, end.month + 1, 0).day;
  return month
      ? DateFormat.yMMMM(locale).format(start)
      : '${date(start)} – ${date(end)}';
}

/// The period of a forecast as a proposal names it: `2027-01-01/2027-01-31`.
String forecastPegPeriod(String number, String locale) {
  final days = number.split('/').map(DateTime.tryParse).toList();
  return switch (days) {
    [final start?, final end?] => forecastPeriod(start, end, locale),
    _ => number,
  };
}

/// What is expected to be sold per product and period (ADR 0109). The planning counts with what
/// customers did not order yet. Whoever may buy or build changes them.
class ForecastsPage extends ConsumerStatefulWidget {
  const ForecastsPage({super.key});

  @override
  ConsumerState<ForecastsPage> createState() => _ForecastsPageState();
}

class _ForecastsPageState extends ConsumerState<ForecastsPage> {
  List<MrpForecast> _items = const [];
  bool _past = false;
  bool _loading = true;
  bool _hasMore = false;
  Object? _error;
  // An answer that a newer request overtook is dropped.
  int _token = 0;

  @override
  void initState() {
    super.initState();
    _load();
  }

  /// The first page, or with [more] the one after the last forecast shown.
  Future<void> _load({bool more = false}) async {
    final token = ++_token;
    if (!more) _items = const [];
    _loading = true;
    _hasMore = false;
    _error = null;
    try {
      final page = await ref
          .read(apiProvider)
          .mrp
          .listForecasts(
            past: _past,
            limit: forecastPageSize,
            after: more ? _items.last.id : null,
          );
      if (!mounted || token != _token) return;
      setState(() {
        _items = [..._items, ...page];
        _hasMore = page.length == forecastPageSize;
        _loading = false;
      });
    } catch (e) {
      if (!mounted || token != _token) return;
      setState(() {
        _error = e;
        _hasMore = more;
        _loading = false;
      });
    }
  }

  void _reload({bool more = false}) => setState(() {
    _load(more: more);
  });

  Future<void> _edit(MrpForecast? forecast) async {
    final saved = await showDialog<bool>(
      context: context,
      builder: (_) => forecast == null
          ? const _NewForecastDialog()
          : _ForecastDialog(forecast: forecast),
    );
    if (saved == true && mounted) _reload();
  }

  Future<void> _delete(MrpForecast f) async {
    final api = ref.read(apiProvider).mrp;
    if (await runAction(context, () => api.deleteForecast(id: f.id)) &&
        mounted) {
      _reload();
    }
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final locale = Localizations.localeOf(context).toString();
    final perms = ref.watch(meProvider).value?.permissions ?? const [];
    final canWrite =
        perms.contains('production.write') ||
        perms.contains('purchasing.write');
    return Scaffold(
      body: ListView(
        padding: const EdgeInsets.all(16),
        children: [
          Wrap(
            spacing: 12,
            runSpacing: 8,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: [
              IconButton(
                tooltip: MaterialLocalizations.of(context).backButtonTooltip,
                onPressed: () =>
                    context.canPop() ? context.pop() : context.go('/mrp'),
                icon: const Icon(AppIcons.arrowBack),
              ),
              Text(
                l.mrpForecasts,
                style: Theme.of(context).textTheme.headlineSmall,
              ),
              FilterChip(
                key: const ValueKey('forecast-past'),
                label: Text(l.mrpForecastPast),
                selected: _past,
                onSelected: (v) {
                  _past = v;
                  _reload();
                },
              ),
              if (canWrite)
                TutorialTarget(
                  id: 'forecast-new',
                  child: FilledButton.icon(
                    key: const ValueKey('forecast-new'),
                    icon: const Icon(AppIcons.add),
                    label: Text(l.mrpForecastNew),
                    onPressed: () => _edit(null),
                  ),
                ),
            ],
          ),
          const SizedBox(height: 12),
          Text(l.mrpForecastsHelp),
          const SizedBox(height: 12),
          if (!_loading && _error == null && _items.isEmpty)
            Text(l.mrpForecastEmpty),
          for (final f in _items)
            ListTile(
              key: ValueKey('forecast-${f.id}'),
              leading: const Icon(AppIcons.trendingUp),
              title: Text('${f.productCode} · ${f.productName}'),
              subtitle: Text(
                [
                  forecastPeriod(f.periodStart, f.periodEnd, locale),
                  l.mrpForecastSold(number(f.sold)),
                  l.mrpForecastRemaining(number(f.remaining)),
                  if (f.notes.isNotEmpty) f.notes,
                ].join(' · '),
              ),
              onTap: canWrite ? () => _edit(f) : null,
              trailing: Row(
                mainAxisSize: MainAxisSize.min,
                children: [
                  Text(
                    number(f.quantity),
                    style: Theme.of(context).textTheme.titleMedium,
                  ),
                  if (canWrite)
                    IconButton(
                      key: ValueKey('forecast-delete-${f.id}'),
                      tooltip: l.delete,
                      icon: const Icon(AppIcons.delete),
                      onPressed: () => _delete(f),
                    ),
                ],
              ),
            ),
          if (_error != null) ...[
            Text(errorMessage(_error!)),
            Align(
              alignment: Alignment.centerLeft,
              child: TextButton(
                onPressed: () => _reload(more: _hasMore),
                child: Text(l.retry),
              ),
            ),
          ] else if (_loading)
            const Center(child: CircularProgressIndicator())
          else if (_hasMore)
            Center(
              child: OutlinedButton(
                key: const ValueKey('forecast-more'),
                onPressed: () => _reload(more: true),
                child: Text(l.mrpLoadMore),
              ),
            ),
        ],
      ),
    );
  }
}

/// The quantity as the server takes it; null when it is not above 0.
String? _quantity(String text) {
  final q = parseDecimalInput(text);
  return q == null || (double.tryParse(q) ?? 0) <= 0 ? null : q;
}

/// The frame of both dialogs: it stays open while it saves and shows why that failed.
class _SaveDialog extends StatefulWidget {
  const _SaveDialog({
    required this.title,
    required this.fields,
    required this.onSave,
  });

  final String title;
  final List<Widget> fields;

  /// Saves; returns what is still missing, or null when it is done.
  final Future<String?> Function() onSave;

  @override
  State<_SaveDialog> createState() => _SaveDialogState();
}

class _SaveDialogState extends State<_SaveDialog> {
  bool _saving = false;
  String? _error;

  Future<void> _save() async {
    setState(() {
      _saving = true;
      _error = null;
    });
    String? error;
    try {
      error = await widget.onSave();
    } catch (e) {
      error = errorMessage(e);
    }
    if (!mounted) return;
    if (error == null) return Navigator.pop(context, true);
    setState(() {
      _saving = false;
      _error = error;
    });
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    return PopScope(
      canPop: !_saving,
      child: AlertDialog(
        title: Text(widget.title),
        content: SizedBox(
          width: 440,
          child: AbsorbPointer(
            absorbing: _saving,
            child: ExcludeFocus(
              excluding: _saving,
              child: SingleChildScrollView(
                child: Column(
                  mainAxisSize: MainAxisSize.min,
                  crossAxisAlignment: CrossAxisAlignment.stretch,
                  spacing: 12,
                  children: [
                    ...widget.fields,
                    if (_error != null)
                      Text(
                        _error!,
                        style: TextStyle(
                          color: Theme.of(context).colorScheme.error,
                        ),
                      ),
                  ],
                ),
              ),
            ),
          ),
        ),
        actions: [
          TextButton(
            onPressed: _saving ? null : () => Navigator.pop(context),
            child: Text(l.cancel),
          ),
          TutorialTarget(
            id: 'forecast-save',
            child: FilledButton(
              key: const ValueKey('forecast-save'),
              onPressed: _saving ? null : _save,
              child: Text(l.save),
            ),
          ),
        ],
      ),
    );
  }
}

/// The same quantity for a number of months or weeks in a row.
class _NewForecastDialog extends ConsumerStatefulWidget {
  const _NewForecastDialog();

  @override
  ConsumerState<_NewForecastDialog> createState() => _NewForecastDialogState();
}

class _NewForecastDialogState extends ConsumerState<_NewForecastDialog> {
  String? _product;
  bool _weeks = false;

  /// How many months or weeks from the current one the first period is.
  int _first = 0;
  final _amount = TextEditingController();
  final _count = TextEditingController(text: '1');
  final _notes = TextEditingController();

  @override
  void dispose() {
    _amount.dispose();
    _count.dispose();
    _notes.dispose();
    super.dispose();
  }

  /// Taken once: with the dialog left open past midnight the chosen period stays the same.
  final _today = DateTime.now();

  /// The month or week so many after the current one.
  (DateTime, DateTime) _period(int n) {
    final now = _today;
    if (_weeks) {
      final monday = now.day - now.weekday + 1 + 7 * n;
      return (
        DateTime.utc(now.year, now.month, monday),
        DateTime.utc(now.year, now.month, monday + 6),
      );
    }
    return (
      DateTime.utc(now.year, now.month + n),
      DateTime.utc(now.year, now.month + n + 1, 0),
    );
  }

  Future<String?> _save() async {
    final quantity = _quantity(_amount.text);
    final count = int.tryParse(_count.text.trim()) ?? 0;
    if (_product == null ||
        quantity == null ||
        count < 1 ||
        count > _maxPeriods) {
      return context.l10n.mrpForecastInvalid(_maxPeriods);
    }
    await ref
        .read(apiProvider)
        .mrp
        .createForecasts(
          body: MrpForecastInput(
            productId: _product!,
            periods: [
              for (var n = _first; n < _first + count; n++)
                MrpForecastPeriod(
                  periodStart: _period(n).$1,
                  periodEnd: _period(n).$2,
                  quantity: quantity,
                ),
            ],
            notes: _notes.text,
          ),
        );
    return null;
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final locale = Localizations.localeOf(context).toString();
    return _SaveDialog(
      title: l.mrpForecastNew,
      onSave: _save,
      fields: [
        SearchPicker<Product>(
          label: l.product,
          display: (p) => '${p.code} · ${p.name}',
          // Typing again after a choice: it no longer holds.
          onTextChanged: (_) => _product = null,
          search: (q) async => [
            for (final p
                in (await ref
                        .read(apiProvider)
                        .products
                        .listProducts(q: q, limit: 20, active: true))
                    .items)
              if (p.productType != 'service') p,
          ],
          onSelected: (p) => _product = p.id,
        ),
        SegmentedButton<bool>(
          key: const ValueKey('forecast-weeks'),
          showSelectedIcon: false,
          segments: [
            ButtonSegment(value: false, label: Text(l.mrpForecastMonths)),
            ButtonSegment(value: true, label: Text(l.mrpForecastWeeks)),
          ],
          selected: {_weeks},
          onSelectionChanged: (v) => setState(() {
            _weeks = v.first;
            _first = 0;
          }),
        ),
        DropdownButtonFormField<int>(
          key: ValueKey('forecast-first-$_weeks'),
          initialValue: _first,
          isExpanded: true,
          decoration: InputDecoration(labelText: l.mrpForecastFirst),
          items: [
            for (var n = 0; n < (_weeks ? 26 : 12); n++)
              DropdownMenuItem(
                value: n,
                child: Text(
                  forecastPeriod(_period(n).$1, _period(n).$2, locale),
                ),
              ),
          ],
          onChanged: (v) => _first = v ?? _first,
        ),
        TextField(
          key: const ValueKey('forecast-count'),
          controller: _count,
          keyboardType: TextInputType.number,
          decoration: InputDecoration(labelText: l.mrpForecastCount),
        ),
        TextField(
          key: const ValueKey('forecast-quantity'),
          controller: _amount,
          keyboardType: const TextInputType.numberWithOptions(decimal: true),
          decoration: InputDecoration(labelText: l.mrpForecastQuantity),
        ),
        TextField(
          key: const ValueKey('forecast-notes'),
          controller: _notes,
          maxLength: 500,
          decoration: InputDecoration(labelText: l.notes),
        ),
      ],
    );
  }
}

/// The quantity and notes of one forecast.
class _ForecastDialog extends ConsumerStatefulWidget {
  const _ForecastDialog({required this.forecast});

  final MrpForecast forecast;

  @override
  ConsumerState<_ForecastDialog> createState() => _ForecastDialogState();
}

class _ForecastDialogState extends ConsumerState<_ForecastDialog> {
  late final _amount = TextEditingController(
    text: editableDecimal(widget.forecast.quantity),
  );
  late final _notes = TextEditingController(text: widget.forecast.notes);

  @override
  void dispose() {
    _amount.dispose();
    _notes.dispose();
    super.dispose();
  }

  Future<String?> _save() async {
    final quantity = _quantity(_amount.text);
    if (quantity == null) return context.l10n.mrpForecastInvalidQuantity;
    final f = widget.forecast;
    await ref
        .read(apiProvider)
        .mrp
        .updateForecast(
          id: f.id,
          body: MrpForecastUpdate(
            periodStart: f.periodStart,
            periodEnd: f.periodEnd,
            quantity: quantity,
            notes: _notes.text,
          ),
        );
    return null;
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final f = widget.forecast;
    final locale = Localizations.localeOf(context).toString();
    return _SaveDialog(
      title: '${f.productCode} · ${f.productName}',
      onSave: _save,
      fields: [
        Text(forecastPeriod(f.periodStart, f.periodEnd, locale)),
        TextField(
          key: const ValueKey('forecast-quantity'),
          controller: _amount,
          keyboardType: const TextInputType.numberWithOptions(decimal: true),
          decoration: InputDecoration(labelText: l.mrpForecastQuantity),
        ),
        TextField(
          key: const ValueKey('forecast-notes'),
          controller: _notes,
          maxLength: 500,
          decoration: InputDecoration(labelText: l.notes),
        ),
      ],
    );
  }
}
