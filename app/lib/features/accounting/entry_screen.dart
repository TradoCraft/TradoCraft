import 'package:decimal/decimal.dart';
import 'package:material_ui/material_ui.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:intl/intl.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/decimal_field.dart';
import '../../shared/format.dart' as fmt;
import '../../shared/live_record_watcher.dart';
import 'accounting_page.dart';
import 'accounting_repository.dart';

/// Where a source document of an entry is shown in the app, if it has a screen.
String? sourceLocation(String? type, String? id) {
  if (type == null || id == null) return null;
  return switch (type) {
    'supplier_invoice' => '/supplier-invoices/$id',
    'purchase_order' => '/purchase-orders/$id',
    'customer' => '/customers/$id',
    _ => null,
  };
}

/// One journal entry: a draft is edited here (keyboard first, with the balance shown as it is
/// typed), saved and posted; a posted entry is read only and can be reversed. Without [id] a new
/// draft is written.
class EntryScreen extends ConsumerStatefulWidget {
  const EntryScreen({super.key, this.id});
  final String? id;

  @override
  ConsumerState<EntryScreen> createState() => _EntryScreenState();
}

/// The editable fields of one line. A line read from the API keeps its [original], so the
/// fields this screen does not edit (partner, tax, due date, analytics, currency) are sent back
/// as they were.
class _Line {
  _Line({
    this.account,
    this.original,
    String label = '',
    String? debit,
    String? credit,
  }) : label = TextEditingController(text: label),
       debit = DecimalInputController(text: fmt.editableDecimal(debit)),
       credit = DecimalInputController(text: fmt.editableDecimal(credit)),
       accountFocus = FocusNode();

  Account? account;
  final JournalLine? original;
  final TextEditingController label;
  final DecimalInputController debit;
  final DecimalInputController credit;
  final FocusNode accountFocus;

  /// A line in a document currency: its amounts follow the currency amount, so they are not
  /// edited here.
  bool get inCurrency => original?.currency != null;

  Decimal get debitValue =>
      Decimal.tryParse(debit.decimal ?? '') ?? Decimal.zero;
  Decimal get creditValue =>
      Decimal.tryParse(credit.decimal ?? '') ?? Decimal.zero;

  /// An amount was typed that is not a number (a blank amount is fine).
  bool get hasInvalidAmount =>
      (debit.text.trim().isNotEmpty && debit.decimal == null) ||
      (credit.text.trim().isNotEmpty && credit.decimal == null);

  bool get isEmpty =>
      account == null &&
      label.text.trim().isEmpty &&
      debitValue == Decimal.zero &&
      creditValue == Decimal.zero;

  /// The line for the API, with the fields this screen does not edit taken from [original].
  LineInput toInput() {
    final o = original;
    return LineInput(
      accountId: account!.id,
      label: label.text.trim(),
      debit: debitValue == Decimal.zero ? null : debitValue.toString(),
      credit: creditValue == Decimal.zero ? null : creditValue.toString(),
      currency: o?.currency,
      amountCurrency: o?.amountCurrency,
      rate: o?.rate,
      partnerType: o?.partnerType,
      partnerId: o?.partnerId,
      taxCode: o?.taxCode,
      taxTags: o == null || o.taxTags.isEmpty ? null : o.taxTags,
      dueDate: o?.dueDate,
      analytics: o == null || o.analytics.isEmpty
          ? null
          : [for (final a in o.analytics) a.analyticAccountId],
    );
  }

  void dispose() {
    label.dispose();
    debit.dispose();
    credit.dispose();
    accountFocus.dispose();
  }
}

class _EntryScreenState extends ConsumerState<EntryScreen> {
  JournalEntry? _entry;
  List<Account> _accounts = const [];
  List<Journal> _journals = const [];
  Object? _loadError;
  bool _loading = true;
  bool _busy = false;
  bool _stale = false;

  String? _journalId;
  final _date = TextEditingController();
  final _reference = TextEditingController();
  final _memo = TextEditingController();
  final _lines = <_Line>[];

  static final _dateFormat = DateFormat('dd/MM/yyyy');

  @override
  void initState() {
    super.initState();
    _load();
  }

  @override
  void dispose() {
    _date.dispose();
    _reference.dispose();
    _memo.dispose();
    for (final l in _lines) {
      l.dispose();
    }
    super.dispose();
  }

  Future<void> _load() async {
    setState(() {
      _loading = true;
      _loadError = null;
    });
    try {
      final accounts = await ref.read(accountRepositoryProvider).all();
      final journals = await ref.read(journalRepositoryProvider).all();
      final entry = widget.id == null
          ? null
          : await ref.read(journalEntryRepositoryProvider).get(widget.id!);
      if (!mounted) return;
      setState(() {
        _accounts = accounts;
        _journals = journals;
        _show(entry);
        _loading = false;
      });
    } catch (e) {
      if (!mounted) return;
      setState(() {
        _loadError = e;
        _loading = false;
      });
    }
  }

  /// Puts [entry] (or a new draft) into the fields.
  void _show(JournalEntry? entry) {
    _entry = entry;
    _stale = false;
    for (final l in _lines) {
      l.dispose();
    }
    _lines.clear();
    final byId = {for (final a in _accounts) a.id: a};
    if (entry == null) {
      final general = _journals.where((j) => j.active && j.kind == 'general');
      final active = _journals.where((j) => j.active);
      _journalId = general.isNotEmpty
          ? general.first.id
          : (active.isNotEmpty ? active.first.id : null);
      _date.text = _dateFormat.format(fmt.businessToday());
      _reference.clear();
      _memo.clear();
      _lines.addAll([_Line(), _Line()]);
    } else {
      _journalId = entry.journalId;
      _date.text = _dateFormat.format(entry.entryDate);
      _reference.text = entry.reference;
      _memo.text = entry.memo;
      for (final line in entry.lines) {
        _lines.add(
          _Line(
            account: byId[line.accountId],
            original: line,
            label: line.label,
            debit: Decimal.parse(line.debit) == Decimal.zero
                ? null
                : line.debit,
            credit: Decimal.parse(line.credit) == Decimal.zero
                ? null
                : line.credit,
          ),
        );
      }
    }
  }

  bool get _editable {
    final perms = ref.read(meProvider).value?.permissions ?? const [];
    return (_entry == null || _entry!.status == 'draft') &&
        perms.contains('accounting.write');
  }

  Decimal get _totalDebit =>
      _lines.fold(Decimal.zero, (s, l) => s + l.debitValue);
  Decimal get _totalCredit =>
      _lines.fold(Decimal.zero, (s, l) => s + l.creditValue);

  DateTime? get _entryDate {
    try {
      final d = _dateFormat.parseStrict(_date.text.trim());
      return DateTime.utc(d.year, d.month, d.day);
    } on FormatException {
      return null;
    }
  }

  void _addLine({bool focus = true}) {
    // A line added while a request runs would be lost when its answer is shown.
    if (_busy) return;
    final line = _Line();
    // A new line takes the difference that is still open, on the side that balances it.
    final diff = _totalDebit - _totalCredit;
    if (diff > Decimal.zero) {
      line.credit.text = fmt.editableDecimal(diff.toString());
    } else if (diff < Decimal.zero) {
      line.debit.text = fmt.editableDecimal((-diff).toString());
    }
    setState(() => _lines.add(line));
    if (focus) {
      WidgetsBinding.instance.addPostFrameCallback(
        (_) => line.accountFocus.requestFocus(),
      );
    }
  }

  void _removeLine(int i) {
    setState(() => _lines.removeAt(i).dispose());
  }

  /// The input for the API, or null (with a message) when a field is not valid.
  JournalEntryInput? _input() {
    final l = context.l10n;
    final date = _entryDate;
    String? problem;
    if (_journalId == null) problem = l.accJournalRequired;
    if (date == null) problem = l.accDateInvalid;
    final lines = <LineInput>[];
    for (final line in _lines) {
      if (line.hasInvalidAmount) {
        problem = l.accAmountInvalid;
        break;
      }
      if (line.isEmpty) continue;
      if (line.account == null) {
        problem = l.accAccountRequired;
        break;
      }
      lines.add(line.toInput());
    }
    if (problem != null) {
      ScaffoldMessenger.of(context)
          .showSnackBar(SnackBar(content: Text(problem)));
      return null;
    }
    return JournalEntryInput(
      journalId: _journalId!,
      entryDate: date!,
      reference: _reference.text.trim(),
      memo: _memo.text.trim(),
      lines: lines,
      version: _entry?.version,
    );
  }

  /// Saves the draft; returns the saved entry, or null when it failed. A new entry moves to its
  /// own location unless [moveTo] is false (posting moves there once it is done).
  Future<JournalEntry?> _save({bool moveTo = true}) async {
    final input = _input();
    if (input == null) return null;
    final repo = ref.read(journalEntryRepositoryProvider);
    setState(() => _busy = true);
    try {
      final saved = _entry == null
          ? await repo.create(input)
          : await repo.update(_entry!.id, input);
      if (!mounted) return saved;
      setState(() {
        _show(saved);
        _busy = false;
      });
      if (moveTo) _moveToSaved(saved.id);
      return saved;
    } catch (e) {
      if (!mounted) return null;
      final changed = isRecordChangedError(e);
      setState(() {
        _busy = false;
        // The reload banner stays until the entry is reloaded, whatever fails next.
        _stale = _stale || changed;
      });
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(
          content: Text(
            changed ? context.l10n.accEntryChangedElsewhere : errorMessage(e),
          ),
        ),
      );
      return null;
    }
  }

  /// Shows the reload banner when [action] fails because the entry changed elsewhere; the
  /// banner stays until the entry is reloaded.
  Future<T> _noticeStale<T>(Future<T> action) async {
    try {
      return await action;
    } catch (e) {
      if (isRecordChangedError(e) && mounted) setState(() => _stale = true);
      rethrow;
    }
  }

  /// A new entry, once saved, is shown at its own location, so a reload or a link finds it.
  void _moveToSaved(String id) {
    if (widget.id == null && mounted) {
      context.replace('/accounting/entries/$id');
    }
  }

  Future<void> _post() async {
    final saved = await _save(moveTo: false);
    if (saved == null || !mounted) return;
    final repo = ref.read(journalEntryRepositoryProvider);
    setState(() => _busy = true);
    JournalEntry? posted;
    await runAction(context, () async {
      posted = await _noticeStale(repo.post(saved.id, saved.version));
    }, success: context.l10n.accEntryPosted);
    if (!mounted) return;
    setState(() {
      if (posted != null) _show(posted);
      _busy = false;
    });
    _moveToSaved(saved.id);
  }

  Future<void> _delete() async {
    final entry = _entry;
    if (entry == null) return;
    final l = context.l10n;
    final sure = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: Text(l.accDeleteDraft),
        content: Text(l.accDeleteDraftConfirm),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(context).pop(false),
            child: Text(l.cancel),
          ),
          FilledButton(
            key: const ValueKey('acc-entry-delete-confirm'),
            onPressed: () => Navigator.of(context).pop(true),
            child: Text(l.delete),
          ),
        ],
      ),
    );
    if (sure != true || !mounted) return;
    final repo = ref.read(journalEntryRepositoryProvider);
    final ok = await runAction(
      context,
      () => _noticeStale(repo.delete(entry.id, version: entry.version)),
    );
    if (ok && mounted) context.go('/accounting');
  }

  Future<void> _reverse() async {
    final entry = _entry;
    if (entry == null) return;
    final l = context.l10n;
    final memo = await askText(context, title: l.accReverse, label: l.accMemo);
    if (memo == null || !mounted) return;
    final repo = ref.read(journalEntryRepositoryProvider);
    JournalEntry? reversal;
    await runAction(context, () async {
      reversal = await repo.reverse(entry.id, memo: memo.trim());
    });
    if (reversal != null && mounted) {
      context.push('/accounting/entries/${reversal!.id}');
    }
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    if (_loading) {
      return Scaffold(
        appBar: AppBar(title: Text(l.accEntry)),
        body: const Center(child: CircularProgressIndicator()),
      );
    }
    if (_loadError != null) {
      return Scaffold(
        appBar: AppBar(title: Text(l.accEntry)),
        body: Center(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              Text(errorMessage(_loadError!)),
              TextButton(onPressed: _load, child: Text(l.retry)),
            ],
          ),
        ),
      );
    }
    final entry = _entry;
    final editable = _editable;
    final perms = ref.watch(meProvider).value?.permissions ?? const [];
    final diff = _totalDebit - _totalCredit;
    final balanced = diff == Decimal.zero && _totalDebit > Decimal.zero;
    final title = entry == null ? l.accNewEntry : (entry.number ?? l.accDraft);
    final source = sourceLocation(entry?.sourceType, entry?.sourceId);
    return CallbackShortcuts(
      bindings: {
        if (editable) ...{
          const SingleActivator(LogicalKeyboardKey.keyS, control: true): () {
            if (!_busy) _save();
          },
          const SingleActivator(LogicalKeyboardKey.enter, control: true): () {
            if (!_busy && balanced && perms.contains('accounting.post')) {
              _post();
            }
          },
          const SingleActivator(LogicalKeyboardKey.keyL, control: true):
              _addLine,
        },
      },
      child: Scaffold(
        appBar: AppBar(
          title: Text(title),
          actions: [
            if (editable && entry != null)
              IconButton(
                key: const ValueKey('acc-entry-delete'),
                tooltip: l.accDeleteDraft,
                icon: const Icon(Icons.delete_outline),
                onPressed: _busy ? null : _delete,
              ),
            if (entry?.status == 'posted' &&
                entry?.reversedBy == null &&
                perms.contains('accounting.post'))
              TextButton.icon(
                key: const ValueKey('acc-entry-reverse'),
                icon: const Icon(Icons.undo),
                label: Text(l.accReverse),
                onPressed: _busy ? null : _reverse,
              ),
            if (editable)
              TextButton(
                key: const ValueKey('acc-entry-save'),
                onPressed: _busy ? null : _save,
                child: Text(l.accSaveDraft),
              ),
            if (editable && perms.contains('accounting.post'))
              Padding(
                padding: const EdgeInsets.symmetric(horizontal: 8),
                child: FilledButton(
                  key: const ValueKey('acc-entry-post'),
                  onPressed: _busy || !balanced ? null : _post,
                  child: Text(l.accPost),
                ),
              ),
          ],
        ),
        body: FocusTraversalGroup(
          child: ListView(
            padding: const EdgeInsets.all(16),
            children: [
              if (_stale)
                MaterialBanner(
                  content: Text(l.accEntryChangedElsewhere),
                  actions: [
                    TextButton(onPressed: _load, child: Text(l.reloadRecord)),
                  ],
                ),
              if (entry != null) _statusRow(context, entry, source),
              // Nothing changes while a request runs: its answer replaces the fields.
              _header(context, editable && !_busy),
              const SizedBox(height: 16),
              _linesTable(context, editable),
              if (editable)
                Align(
                  alignment: Alignment.centerLeft,
                  child: TextButton.icon(
                    key: const ValueKey('acc-entry-add-line'),
                    onPressed: _busy ? null : _addLine,
                    icon: const Icon(Icons.add),
                    label: Text(l.accAddLine),
                  ),
                ),
              const Divider(),
              _totals(context, diff),
              if (editable)
                Padding(
                  padding: const EdgeInsets.only(top: 8),
                  child: Text(
                    l.accEntryShortcuts,
                    style: Theme.of(context).textTheme.bodySmall,
                  ),
                ),
            ],
          ),
        ),
      ),
    );
  }

  Widget _statusRow(BuildContext context, JournalEntry entry, String? source) {
    final l = context.l10n;
    return Padding(
      padding: const EdgeInsets.only(bottom: 12),
      child: Wrap(
        spacing: 12,
        runSpacing: 8,
        crossAxisAlignment: WrapCrossAlignment.center,
        children: [
          Chip(
            key: const ValueKey('acc-entry-status'),
            label: Text(entryStatusLabel(l, entry.status)),
          ),
          if (entry.reversedOf != null)
            ActionChip(
              key: const ValueKey('acc-entry-reversed-of'),
              label: Text(l.accReversalOf),
              onPressed: () =>
                  context.push('/accounting/entries/${entry.reversedOf}'),
            ),
          if (entry.reversedBy != null)
            ActionChip(
              key: const ValueKey('acc-entry-reversed-by'),
              label: Text(l.accReversedBy),
              onPressed: () =>
                  context.push('/accounting/entries/${entry.reversedBy}'),
            ),
          if (source != null)
            ActionChip(
              key: const ValueKey('acc-entry-source'),
              avatar: const Icon(Icons.open_in_new, size: 18),
              label: Text(l.accSourceDocument),
              onPressed: () => context.push(source),
            )
          else if (entry.sourceType != null)
            Text('${l.accSourceDocument}: ${entry.sourceType}'),
        ],
      ),
    );
  }

  Widget _header(BuildContext context, bool editable) {
    final l = context.l10n;
    final journals = [
      for (final j in _journals)
        if (j.active || j.id == _journalId) j,
    ];
    return Wrap(
      spacing: 16,
      runSpacing: 8,
      children: [
        SizedBox(
          width: 240,
          child: DropdownButtonFormField<String>(
            key: const ValueKey('acc-entry-journal'),
            initialValue: _journalId,
            decoration: InputDecoration(labelText: l.accJournal),
            items: [
              for (final j in journals)
                DropdownMenuItem(
                  value: j.id,
                  child: Text('${j.code}  ${j.name}'),
                ),
            ],
            onChanged: editable ? (v) => setState(() => _journalId = v) : null,
          ),
        ),
        SizedBox(
          width: 160,
          child: TextField(
            key: const ValueKey('acc-entry-date'),
            controller: _date,
            enabled: editable,
            autofocus: editable && _entry == null,
            decoration: InputDecoration(
              labelText: l.date,
              hintText: 'dd/mm/yyyy',
              errorText: editable && _entryDate == null
                  ? l.accDateInvalid
                  : null,
            ),
            onChanged: (_) => setState(() {}),
          ),
        ),
        SizedBox(
          width: 200,
          child: TextField(
            key: const ValueKey('acc-entry-reference'),
            controller: _reference,
            enabled: editable,
            decoration: InputDecoration(labelText: l.accReference),
          ),
        ),
        SizedBox(
          width: 360,
          child: TextField(
            key: const ValueKey('acc-entry-memo'),
            controller: _memo,
            enabled: editable,
            decoration: InputDecoration(labelText: l.accMemo),
          ),
        ),
      ],
    );
  }

  Widget _linesTable(BuildContext context, bool editable) {
    final l = context.l10n;
    final header = Theme.of(context).textTheme.labelLarge;
    return Column(
      children: [
        Row(
          children: [
            Expanded(flex: 3, child: Text(l.accAccount, style: header)),
            const SizedBox(width: 8),
            Expanded(flex: 3, child: Text(l.accLabel, style: header)),
            const SizedBox(width: 8),
            Expanded(
              flex: 2,
              child: Text(l.accDebit, style: header, textAlign: TextAlign.end),
            ),
            const SizedBox(width: 8),
            Expanded(
              flex: 2,
              child: Text(l.accCredit, style: header, textAlign: TextAlign.end),
            ),
            const SizedBox(width: 48),
          ],
        ),
        for (var i = 0; i < _lines.length; i++) _lineRow(context, i, editable),
      ],
    );
  }

  Widget _lineRow(BuildContext context, int i, bool editable) {
    final l = context.l10n;
    final line = _lines[i];
    final last = i == _lines.length - 1;
    final enabled = editable && !_busy;
    final amountsEnabled = enabled && !line.inCurrency;
    return Padding(
      key: ObjectKey(line),
      padding: const EdgeInsets.symmetric(vertical: 4),
      child: Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Expanded(
            flex: 3,
            child: editable
                ? _AccountField(
                    key: ValueKey('acc-line-account-$i'),
                    accounts: _accounts,
                    initial: line.account,
                    focusNode: line.accountFocus,
                    enabled: enabled,
                    onSelected: (a) => setState(() => line.account = a),
                  )
                : Text(
                    line.account == null
                        ? ''
                        : '${line.account!.code}  ${line.account!.name}',
                  ),
          ),
          const SizedBox(width: 8),
          Expanded(
            flex: 3,
            child: TextField(
              key: ValueKey('acc-line-label-$i'),
              controller: line.label,
              enabled: enabled,
              decoration: InputDecoration(isDense: true, hintText: l.accLabel),
            ),
          ),
          const SizedBox(width: 8),
          Expanded(
            flex: 2,
            child: DecimalField(
              fieldKey: ValueKey('acc-line-debit-$i'),
              controller: line.debit,
              enabled: amountsEnabled,
              textAlign: TextAlign.end,
              decoration: const InputDecoration(isDense: true),
              onChanged: (_) => setState(() {}),
            ),
          ),
          const SizedBox(width: 8),
          Expanded(
            flex: 2,
            child: DecimalField(
              fieldKey: ValueKey('acc-line-credit-$i'),
              controller: line.credit,
              enabled: amountsEnabled,
              textAlign: TextAlign.end,
              decoration: InputDecoration(
                isDense: true,
                helperText: line.inCurrency
                    ? '${line.original!.currency} ${fmt.number(line.original!.amountCurrency ?? '0')}'
                    : null,
              ),
              onChanged: (_) => setState(() {}),
              // Enter on the last amount opens the next line.
              onSubmitted: enabled && last ? (_) => _addLine() : null,
            ),
          ),
          SizedBox(
            width: 48,
            child: editable && _lines.length > 1
                ? IconButton(
                    key: ValueKey('acc-line-remove-$i'),
                    tooltip: l.accRemoveLine,
                    icon: const Icon(Icons.close),
                    onPressed: _busy ? null : () => _removeLine(i),
                  )
                : null,
          ),
        ],
      ),
    );
  }

  Widget _totals(BuildContext context, Decimal diff) {
    final l = context.l10n;
    final style = Theme.of(context).textTheme.titleSmall;
    final scheme = Theme.of(context).colorScheme;
    return Row(
      children: [
        Expanded(
          flex: 6,
          child: Semantics(
            liveRegion: true,
            child: Text(
              diff == Decimal.zero
                  ? l.accBalanced
                  : l.accOutOfBalance(fmt.number(diff.abs().toString())),
              key: const ValueKey('acc-entry-balance'),
              style: style?.copyWith(
                color: diff == Decimal.zero ? null : scheme.error,
              ),
            ),
          ),
        ),
        const SizedBox(width: 8),
        Expanded(
          flex: 2,
          child: Text(
            fmt.number(_totalDebit.toString()),
            key: const ValueKey('acc-entry-total-debit'),
            style: style,
            textAlign: TextAlign.end,
          ),
        ),
        const SizedBox(width: 8),
        Expanded(
          flex: 2,
          child: Text(
            fmt.number(_totalCredit.toString()),
            key: const ValueKey('acc-entry-total-credit'),
            style: style,
            textAlign: TextAlign.end,
          ),
        ),
        const SizedBox(width: 48),
      ],
    );
  }
}

/// Picks an account by typing its code or a part of its name; the arrow keys move through the
/// matches and Enter takes the highlighted one.
class _AccountField extends StatefulWidget {
  const _AccountField({
    super.key,
    required this.accounts,
    required this.initial,
    required this.focusNode,
    this.enabled = true,
    required this.onSelected,
  });

  final List<Account> accounts;
  final Account? initial;
  final FocusNode focusNode;
  final bool enabled;

  /// Called with the picked account, and with null once the text no longer shows it.
  final ValueChanged<Account?> onSelected;

  static String display(Account a) => '${a.code}  ${a.name}';

  @override
  State<_AccountField> createState() => _AccountFieldState();
}

class _AccountFieldState extends State<_AccountField> {
  late final _controller = TextEditingController(
    text: widget.initial == null ? '' : _AccountField.display(widget.initial!),
  );
  late Account? _selected = widget.initial;

  @override
  void initState() {
    super.initState();
    _controller.addListener(_textChanged);
  }

  /// Editing the text drops the account it showed: a new one has to be picked.
  void _textChanged() {
    final selected = _selected;
    if (selected != null &&
        _controller.text != _AccountField.display(selected)) {
      _selected = null;
      widget.onSelected(null);
    }
  }

  void _select(Account account) {
    _selected = account;
    widget.onSelected(account);
  }

  @override
  void dispose() {
    _controller.removeListener(_textChanged);
    _controller.dispose();
    super.dispose();
  }

  Iterable<Account> _matches(TextEditingValue value) {
    final q = value.text.trim().toLowerCase();
    final active = widget.accounts.where((a) => a.active);
    if (q.isEmpty) return active.take(20);
    final byCode = active.where((a) => a.code.toLowerCase().startsWith(q));
    final byName = active.where(
      (a) =>
          !a.code.toLowerCase().startsWith(q) &&
          a.name.toLowerCase().contains(q),
    );
    return [...byCode, ...byName].take(20);
  }

  @override
  Widget build(BuildContext context) => RawAutocomplete<Account>(
    textEditingController: _controller,
    focusNode: widget.focusNode,
    displayStringForOption: _AccountField.display,
    optionsBuilder: _matches,
    onSelected: _select,
    fieldViewBuilder: (context, controller, focusNode, onFieldSubmitted) =>
        TextField(
          controller: controller,
          focusNode: focusNode,
          enabled: widget.enabled,
          decoration: InputDecoration(
            isDense: true,
            hintText: context.l10n.accAccountHint,
          ),
          onSubmitted: (_) => onFieldSubmitted(),
        ),
    optionsViewBuilder: (context, onSelected, options) {
      final highlighted = AutocompleteHighlightedOption.of(context);
      final list = options.toList();
      return Align(
        alignment: Alignment.topLeft,
        child: Material(
          elevation: 4,
          child: ConstrainedBox(
            constraints: const BoxConstraints(maxHeight: 280, maxWidth: 420),
            child: ListView.builder(
              padding: EdgeInsets.zero,
              shrinkWrap: true,
              itemCount: list.length,
              itemBuilder: (context, i) => ListTile(
                dense: true,
                selected: i == highlighted,
                title: Text(_AccountField.display(list[i])),
                onTap: () => onSelected(list[i]),
              ),
            ),
          ),
        ),
      );
    },
  );
}
