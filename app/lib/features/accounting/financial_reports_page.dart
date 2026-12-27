import 'dart:typed_data';

import 'package:decimal/decimal.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';
import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../app/workspace.dart';
import '../../l10n/l10n.dart';
import '../../shared/actions.dart';
import '../../shared/file_export.dart';
import '../../shared/format.dart' as fmt;
import 'budgets_page.dart' show budgetStatusLabel;
import '../tutorial/targets.dart';

/// What a report is asked for; equal choices give the same key.
typedef ReportQuery = ({
  String report,
  String? year,
  int? from,
  int? to,
  String? compare,
  String? layout,
  String? dimension,
  String? analytic,
  String? budget,
  String language,
});

final _yearsProvider = FutureProvider.autoDispose<List<FiscalYear>>(
  (ref) => ref.watch(apiProvider).accounting.listYears(),
);

final _layoutsProvider = FutureProvider.autoDispose<List<ReportLayout>>(
  (ref) => ref.watch(apiProvider).accounting.listReportLayouts(),
);

final _dimensionsProvider = FutureProvider.autoDispose<List<AnalyticDimension>>(
  (ref) => ref.watch(apiProvider).accounting.listDimensions(),
);

final _analyticsProvider = FutureProvider.autoDispose<List<AnalyticAccount>>(
  (ref) => ref.watch(apiProvider).accounting.listAnalyticAccounts(),
);

final _statementProvider = FutureProvider.autoDispose
    .family<FinancialStatement, ReportQuery>(
      (ref, q) => ref
          .watch(apiProvider)
          .accounting
          .financialStatement(
            kind: q.report,
            fiscalYearId: q.year,
            fromPeriod: q.from,
            toPeriod: q.to,
            compare: q.compare,
            layoutId: q.layout,
            dimensionId: q.dimension,
            analyticAccountId: q.analytic,
            language: q.language,
          ),
    );

final _trialBalanceProvider = FutureProvider.autoDispose
    .family<TrialBalance, ReportQuery>(
      (ref, q) => ref
          .watch(apiProvider)
          .accounting
          .trialBalance(
            fiscalYearId: q.year,
            fromPeriod: q.from,
            toPeriod: q.to,
          ),
    );

final _vatProvider = FutureProvider.autoDispose.family<VatReport, ReportQuery>(
  (ref, q) => ref
      .watch(apiProvider)
      .accounting
      .vatReport(fiscalYearId: q.year, fromPeriod: q.from, toPeriod: q.to),
);

typedef _VatLinesQuery = ({ReportQuery report, String? tag, String? account});

final _vatLinesProvider = FutureProvider.autoDispose
    .family<VatReportLines, _VatLinesQuery>(
      (ref, q) => ref
          .watch(apiProvider)
          .accounting
          .vatReportLines(
            fiscalYearId: q.report.year,
            fromPeriod: q.report.from,
            toPeriod: q.report.to,
            tag: q.tag,
            accountId: q.account,
          ),
    );

final _belgianVatProvider = FutureProvider.autoDispose
    .family<BelgianVatReturn, ReportQuery>(
      (ref, q) => ref
          .watch(apiProvider)
          .accounting
          .belgianVatReturn(
            fiscalYearId: q.year,
            fromPeriod: q.from,
            toPeriod: q.to,
            language: q.language,
          ),
    );

final _belgianVatLinesProvider = FutureProvider.autoDispose
    .family<BelgianVatLines, ({ReportQuery report, String grid})>(
      (ref, q) => ref
          .watch(apiProvider)
          .accounting
          .belgianVatReturnLines(
            fiscalYearId: q.report.year,
            fromPeriod: q.report.from,
            toPeriod: q.report.to,
            grid: q.grid,
          ),
    );

final _clientListingProvider = FutureProvider.autoDispose
    .family<ClientListing, ({int year, String language})>(
      (ref, q) => ref
          .watch(apiProvider)
          .accounting
          .belgianClientListing(year: q.year, language: q.language),
    );

final _intraEuListingProvider = FutureProvider.autoDispose
    .family<IntraEuListing, ReportQuery>(
      (ref, q) => ref
          .watch(apiProvider)
          .accounting
          .belgianIntraEuListing(
            fiscalYearId: q.year,
            fromPeriod: q.from,
            toPeriod: q.to,
            language: q.language,
          ),
    );

/// The country of the company, which decides the statutory reports it has.
final _countryProvider = FutureProvider.autoDispose<String>(
  (ref) async =>
      (await ref.watch(apiProvider).accounting.getSettings()).countryCode,
);

final _budgetsProvider = FutureProvider.autoDispose<List<Budget>>(
  (ref) => ref.watch(apiProvider).accounting.listBudgets(),
);

final _budgetReportProvider = FutureProvider.autoDispose
    .family<BudgetReport, ReportQuery>(
      (ref, q) => ref
          .watch(apiProvider)
          .accounting
          .budgetReport(
            budgetId: q.budget,
            fiscalYearId: q.year,
            fromPeriod: q.from,
            toPeriod: q.to,
            dimensionId: q.dimension,
            analyticAccountId: q.analytic,
            language: q.language,
          ),
    );

typedef _OrderBudgetQuery = ({String dimension, String? year, String? budget});

final _orderBudgetProvider = FutureProvider.autoDispose
    .family<OrderBudgetReport, _OrderBudgetQuery>(
      (ref, q) => ref
          .watch(apiProvider)
          .purchasing
          .orderBudgetReport(
            dimensionId: q.dimension,
            fiscalYearId: q.year,
            budgetId: q.budget,
          ),
    );

/// An amount of a table: nothing for zero, so that the rest stands out.
String _amount(String v) =>
    (Decimal.tryParse(v) ?? Decimal.zero) == Decimal.zero ? '' : fmt.number(v);

String _day(DateTime d) => d.toIso8601String().split('T').first;

/// The financial reports (ADR 0141, ADR 0142): profit and loss, balance sheet, cash flow, trial
/// balance and VAT on the screen, with the ledger behind each account, and those and the general ledger and journals
/// as files.
class FinancialReportsPage extends ConsumerStatefulWidget {
  const FinancialReportsPage({super.key});

  @override
  ConsumerState<FinancialReportsPage> createState() =>
      _FinancialReportsPageState();
}

class _FinancialReportsPageState extends ConsumerState<FinancialReportsPage> {
  String _report = 'profit_loss';
  String? _year;
  int? _from;
  int? _to;
  String? _compare;

  /// The layout chosen per report; none is the default one.
  final Map<String, String> _layouts = {};

  /// `d:` and a dimension (a column per value) or `a:` and one analytic account.
  String? _analytic;

  /// The budget compared with; none is the one of the year that was approved last.
  String? _budget;

  /// The dimension of the budget with orders; none is the project.
  String? _orderDimension;

  /// The year of the client listing: it is of a calendar year, whatever the fiscal years are.
  int _calendarYear = fmt.businessToday().year - 1;
  bool _accounts = true;
  bool _busy = false;

  bool get _statement =>
      const {'profit_loss', 'balance_sheet', 'cash_flow'}.contains(_report);

  /// Whether the report can be of analytic values.
  bool get _perAnalytic => const {'profit_loss', 'budget'}.contains(_report);

  /// Budget, expenses and purchase orders of a whole year, which is only on the screen.
  bool get _orders => _report == 'order_budget';

  String? _dimension(List<AnalyticDimension> dimensions) =>
      _orderDimension ??
      (dimensions.where((d) => d.code == 'project').firstOrNull ??
              dimensions.firstOrNull)
          ?.id;

  bool get _clients => _report == 'belgian_client_listing';

  /// The listings have their own address for the file.
  bool get _listing => _clients || _report == 'belgian_intra_eu_listing';

  bool get _fileOnly =>
      const {'general_ledger', 'journals', 'fixed_assets'}.contains(_report);

  ReportQuery get _query {
    final analytic = _perAnalytic ? _analytic : null;
    final perValue = analytic?.startsWith('d:') ?? false;
    return (
      report: _report,
      year: _year,
      from: _from,
      to: _to,
      // A column per value leaves no room for a comparison.
      compare: _statement && !perValue ? _compare : null,
      layout: _layouts[_report],
      dimension: perValue ? analytic!.substring(2) : null,
      analytic: perValue ? null : analytic?.substring(2),
      budget: _report == 'budget' ? _budget : null,
      language: Localizations.localeOf(context).languageCode,
    );
  }

  Future<void> _download(String format) async {
    final q = _query;
    setState(() => _busy = true);
    await runAction(context, () async {
      final bytes = await downloadBytes(
        ref.read(dioProvider),
        _listing
            ? '/api/v1/accounting/${q.report.replaceAll('_', '-')}/file'
            : '/api/v1/accounting/reports/${q.report}/export',
        queryParameters: {
          'format': format,
          'language': q.language,
          if (_clients)
            'year': _calendarYear
          else ...{
            'fiscal_year_id': ?q.year,
            'from_period': ?q.from,
            'to_period': ?q.to,
          },
          'compare': ?q.compare,
          'layout_id': ?q.layout,
          'dimension_id': ?q.dimension,
          'analytic_account_id': ?q.analytic,
          'budget_id': ?q.budget,
          if (_statement && !_accounts) 'lines_only': true,
        },
      );
      if (!mounted) return;
      await saveExport(
        context,
        ref,
        '${q.report.replaceAll('_', '-')}.$format',
        Uint8List.fromList(bytes),
      );
    });
    if (mounted) setState(() => _busy = false);
  }

  /// The file for the Belgian VAT portal, after what the user wants to say in it.
  Future<void> _intervat() async {
    final q = _query;
    final options = await showDialog<Map<String, dynamic>>(
      context: context,
      builder: (_) => _IntervatDialog(vatReturn: !_listing),
    );
    if (options == null || !mounted) return;
    setState(() => _busy = true);
    await runAction(context, () async {
      final report = q.report.replaceAll('_', '-');
      final bytes = await downloadBytes(
        ref.read(dioProvider),
        '/api/v1/accounting/${_listing ? '' : 'reports/'}$report/intervat',
        queryParameters: {
          'language': q.language,
          if (_clients)
            'year': _calendarYear
          else ...{
            'fiscal_year_id': ?q.year,
            'from_period': ?q.from,
            'to_period': ?q.to,
          },
          ...options,
        },
      );
      if (!mounted) return;
      await saveExport(
        context,
        ref,
        'intervat-$report.xml',
        Uint8List.fromList(bytes),
      );
    });
    if (mounted) setState(() => _busy = false);
  }

  Widget _choice<T>(
    String key,
    String label,
    T value,
    List<(T, String)> options,
    void Function(T?) onChanged, {
    double width = 210,
  }) => SizedBox(
    width: width,
    child: DropdownButtonFormField<T>(
      // A value set elsewhere (another year) has to show too.
      key: ValueKey('$key-$value'),
      initialValue: value,
      isExpanded: true,
      decoration: InputDecoration(labelText: label, isDense: true),
      items: [
        for (final (v, text) in options)
          DropdownMenuItem(
            value: v,
            child: Text(text, overflow: TextOverflow.ellipsis),
          ),
      ],
      onChanged: onChanged,
    ),
  );

  Widget _choices(AppLocalizations l, List<FiscalYear> years) {
    final today = fmt.businessToday();
    if (_clients) {
      return _choice<int>(
        'acc-report-calendar-year',
        l.accReportCalendarYear,
        _calendarYear,
        [for (var i = 0; i < 6; i++) (today.year - i, '${today.year - i}')],
        (v) => setState(() => _calendarYear = v ?? _calendarYear),
      );
    }
    final year =
        years.where((y) => y.id == _year).firstOrNull ??
        years
            .where(
              (y) => !y.startDate.isAfter(today) && !y.endDate.isBefore(today),
            )
            .firstOrNull;
    final periods = year?.periods ?? const <FiscalPeriod>[];
    String month(FiscalPeriod p) =>
        '${p.number} (${fmt.date(p.startDate)} - ${fmt.date(p.endDate)})';
    final layouts = [
      for (final x in ref.watch(_layoutsProvider).value ?? const [])
        if (x.kind == _report) x,
    ];
    final generic = layouts.every((x) => x.id == null);
    final dimensions =
        ref.watch(_dimensionsProvider).value ?? const <AnalyticDimension>[];
    final analytics = ref.watch(_analyticsProvider).value ?? const [];
    final budgets = [
      if (_report == 'budget' || _orders)
        for (final b in ref.watch(_budgetsProvider).value ?? const <Budget>[])
          if (b.fiscalYearId == year?.id) b,
    ];
    return Wrap(
      spacing: 12,
      runSpacing: 12,
      crossAxisAlignment: WrapCrossAlignment.center,
      children: [
        _choice<String?>(
          'acc-report-year',
          l.accReportYear,
          year?.id,
          [
            if (year == null) (null, '…'),
            for (final y in years) (y.id, y.name),
          ],
          (v) => setState(() {
            _year = v;
            _from = null;
            _to = null;
            _budget = null;
          }),
          width: 140,
        ),
        if (!_orders) ...[
          _choice<int?>(
            'acc-report-from',
            l.accReportFrom,
            _from,
            [
              (null, l.accReportFirst),
              for (final p in periods) (p.number, month(p)),
            ],
            (v) => setState(() {
              _from = v;
              if (v != null && _to != null && _to! < v) _to = v;
            }),
          ),
          _choice<int?>(
            'acc-report-to',
            l.accReportTo,
            _to,
            [
              (null, l.accReportLast),
              for (final p in periods) (p.number, month(p)),
            ],
            (v) => setState(() {
              _to = v;
              if (v != null && _from != null && _from! > v) _from = v;
            }),
          ),
        ],
        if (_orders && dimensions.isNotEmpty)
          _choice<String?>(
            'acc-report-dimension',
            l.accReportAnalytic,
            _dimension(dimensions),
            [for (final d in dimensions) (d.id, d.name)],
            (v) => setState(() => _orderDimension = v),
          ),
        if (_statement && _query.dimension == null)
          _choice<String?>('acc-report-compare', l.accReportCompare, _compare, [
            (null, l.accReportNoCompare),
            ('previous_year', l.accReportPreviousYear),
            ('previous_period', l.accReportPreviousPeriod),
            ('periods', l.accReportPerPeriod),
          ], (v) => setState(() => _compare = v)),
        if (_report == 'budget' || _orders)
          _choice<String?>('acc-report-budget', l.accBudget, _budget, [
            (null, l.accReportLatestBudget),
            for (final b in budgets)
              (b.id, '${b.name} (${budgetStatusLabel(l, b.status)})'),
            // While the list is read, or when the budget is gone.
            if (_budget != null && budgets.every((b) => b.id != _budget))
              (_budget, '…'),
          ], (v) => setState(() => _budget = v)),
        if (_perAnalytic && analytics.isNotEmpty)
          _choice<String?>(
            'acc-report-analytic',
            l.accReportAnalytic,
            _analytic,
            [
              (null, l.accReportAll),
              for (final d in dimensions)
                ('d:${d.id}', l.accReportPerValue(d.name)),
              for (final a in analytics) ('a:${a.id}', '${a.code} ${a.name}'),
            ],
            (v) => setState(() => _analytic = v),
            width: 260,
          ),
        if (_statement && !generic)
          _choice<String?>(
            'acc-report-layout',
            l.accReportLayout,
            _layouts[_report],
            [
              (null, l.accReportDefaultLayout),
              for (final x in layouts)
                if (x.id != null) (x.id, x.name),
            ],
            (v) => setState(() {
              v == null ? _layouts.remove(_report) : _layouts[_report] = v;
            }),
          ),
        if (_statement)
          FilterChip(
            key: const ValueKey('acc-report-accounts'),
            label: Text(l.accReportAccounts),
            selected: _accounts,
            onSelected: (v) => setState(() => _accounts = v),
          ),
      ],
    );
  }

  Widget _wait(AsyncValue<Widget> value) => value.when(
    data: (w) => w,
    loading: () => const Padding(
      padding: EdgeInsets.all(16),
      child: Center(child: CircularProgressIndicator()),
    ),
    error: (e, _) => Text(errorMessage(e)),
  );

  Widget _body(AppLocalizations l) {
    final q = _query;
    if (_fileOnly) return Text(l.accReportFileOnly);
    if (_orders) {
      return _wait(
        ref.watch(_dimensionsProvider).whenData((all) {
          final dimension = _dimension(all);
          if (dimension == null) return Text(l.accOrderBudgetEmpty);
          final report = _orderBudgetProvider((
            dimension: dimension,
            year: _year,
            budget: _budget,
          ));
          return _wait(
            ref.watch(report).whenData((r) => _OrderBudgetTable(report: r)),
          );
        }),
      );
    }
    return _wait(switch (_report) {
      'vat' =>
        ref.watch(_vatProvider(q)).whenData((v) => _VatTable(query: q, vat: v)),
      'belgian_vat_return' =>
        ref
            .watch(_belgianVatProvider(q))
            .whenData((r) => _BelgianVatTable(query: q, vatReturn: r)),
      'belgian_client_listing' =>
        ref
            .watch(
              _clientListingProvider((
                year: _calendarYear,
                language: q.language,
              )),
            )
            .whenData((r) => _ClientListingTable(listing: r)),
      'belgian_intra_eu_listing' =>
        ref
            .watch(_intraEuListingProvider(q))
            .whenData((r) => _IntraEuListingTable(listing: r)),
      'trial_balance' =>
        ref
            .watch(_trialBalanceProvider(q))
            .whenData((t) => _TrialBalanceTable(balance: t)),
      'budget' =>
        ref
            .watch(_budgetReportProvider(q))
            .whenData((r) => _BudgetTable(report: r)),
      _ =>
        ref
            .watch(_statementProvider(q))
            .whenData(
              (s) => _StatementTable(
                statement: s,
                accounts: _accounts,
                analytic: q.dimension != null || q.analytic != null,
              ),
            ),
    });
  }

  @override
  Widget build(BuildContext context) {
    // A customer opens in a tab of its own: back from there, its number may be another one.
    ref.listen(workspaceProvider.select((w) => w.active), (_, active) {
      if (active != null) return;
      ref.invalidate(_clientListingProvider);
      ref.invalidate(_intraEuListingProvider);
    });
    final l = context.l10n;
    final years = ref.watch(_yearsProvider);
    final names = [
      ('profit_loss', l.accReportProfitLoss),
      ('balance_sheet', l.accReportBalanceSheet),
      ('cash_flow', l.accReportCashFlow),
      ('trial_balance', l.accReportTrialBalance),
      ('vat', l.accReportVat),
      if (ref.watch(_countryProvider).value == 'BE') ...[
        ('belgian_vat_return', l.accReportBelgianVat),
        ('belgian_client_listing', l.accReportClientListing),
        ('belgian_intra_eu_listing', l.accReportIntraEuListing),
      ],
      ('general_ledger', l.accReportGeneralLedger),
      ('journals', l.accJournals),
      ('fixed_assets', l.accReportFixedAssets),
      ('budget', l.accReportBudget),
      if (can(ref, 'purchasing.read')) ('order_budget', l.accReportOrderBudget),
    ];
    return ListView(
      padding: const EdgeInsets.all(16),
      children: [
        Wrap(
          spacing: 8,
          runSpacing: 8,
          children: [
            for (final (id, name) in names)
              ChoiceChip(
                key: ValueKey('acc-report-$id'),
                label: TutorialTarget(id: 'acc-report-$id', child: Text(name)),
                selected: _report == id,
                onSelected: (_) => setState(() => _report = id),
              ),
          ],
        ),
        const SizedBox(height: 16),
        _wait(years.whenData((y) => _choices(l, y))),
        const SizedBox(height: 12),
        Wrap(
          spacing: 8,
          runSpacing: 8,
          children: [
            for (final (format, name) in [
              if (!_orders) ...[
                ('pdf', 'PDF'),
                ('xlsx', 'Excel'),
                ('csv', 'CSV'),
              ],
            ])
              OutlinedButton.icon(
                key: ValueKey('acc-report-file-$format'),
                icon: const Icon(Icons.download, size: 18),
                label: Text(name),
                onPressed: _busy ? null : () => _download(format),
              ),
            if (_listing || _report == 'belgian_vat_return')
              OutlinedButton.icon(
                key: const ValueKey('acc-report-intervat'),
                icon: const Icon(Icons.download, size: 18),
                label: Text(l.accReportIntervat),
                onPressed: _busy ? null : _intervat,
              ),
          ],
        ),
        const SizedBox(height: 12),
        _body(l),
      ],
    );
  }
}

/// Opens the ledger of an account over the days of the report.
void _openLedger(
  BuildContext context,
  String account, {
  DateTime? from,
  required DateTime to,
  String? analytic,
  String? withoutDimension,
  bool withoutClosing = false,
}) => context.push(
  Uri(
    path: '/accounting/accounts/$account/ledger',
    queryParameters: {
      if (from != null) 'from': _day(from),
      'to': _day(to),
      'analytic': ?analytic,
      'without': ?withoutDimension,
      if (withoutClosing) 'closing': '0',
    },
  ).toString(),
);

/// A table that scrolls sideways when it has many columns.
class _Table extends StatelessWidget {
  const _Table({super.key, required this.columns, required this.rows});

  final List<DataColumn> columns;
  final List<DataRow> rows;

  @override
  Widget build(BuildContext context) => SingleChildScrollView(
    scrollDirection: Axis.horizontal,
    child: DataTable(
      showCheckboxColumn: false,
      headingRowHeight: 40,
      dataRowMinHeight: 30,
      dataRowMaxHeight: 36,
      columns: columns,
      rows: rows,
    ),
  );
}

class _StatementTable extends StatelessWidget {
  const _StatementTable({
    required this.statement,
    required this.accounts,
    required this.analytic,
  });

  final FinancialStatement statement;
  final bool accounts;

  /// Amounts are of analytic values, which the ledger of an account cannot be limited to.
  final bool analytic;

  String _heading(AppLocalizations l, StatementColumn c) =>
      switch (c.columnType) {
        'total' => l.total,
        'without_analytic' => l.accReportWithoutValue,
        'analytic' => c.analyticName ?? '',
        _ when statement.kind == 'balance_sheet' => fmt.date(c.toDate),
        _ => '${fmt.date(c.fromDate)} -\n${fmt.date(c.toDate)}',
      };

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final theme = Theme.of(context);
    final bold = theme.textTheme.bodyMedium?.copyWith(
      fontWeight: FontWeight.bold,
    );
    final sheet = statement.kind == 'balance_sheet';
    // The ledger of one amount is that of its own column. The name opens the first column, or
    // the total when the columns are parts of one period.
    void open(StatementAccount a, StatementColumn c) => _openLedger(
      context,
      a.accountId,
      from: sheet ? null : c.fromDate,
      to: c.toDate,
    );
    final whole = statement.columns.last.columnType == 'total'
        ? statement.columns.last
        : statement.columns.first;
    // A cash account is on two lines: that of the start and that of the end.
    DataRow account(StatementAccount a, int level, String line) => DataRow(
      key: ValueKey('acc-report-account-$line-${a.accountId}'),
      onSelectChanged: (_) => open(a, whole),
      cells: [
        DataCell(
          Padding(
            padding: EdgeInsets.only(left: 16.0 * level),
            child: Text('${a.code}  ${a.name}'),
          ),
        ),
        for (final (i, v) in a.amounts.indexed)
          DataCell(
            Text(_amount(v)),
            onTap: () => open(a, statement.columns[i]),
          ),
      ],
    );
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        if (analytic && (accounts || statement.unassigned.isNotEmpty))
          Padding(
            padding: const EdgeInsets.only(bottom: 8),
            child: Text(l.accReportLedgerScope),
          ),
        _Table(
          key: const ValueKey('acc-report-table'),
          columns: [
            DataColumn(label: Text(statement.currency)),
            for (final c in statement.columns)
              DataColumn(label: Text(_heading(l, c)), numeric: true),
          ],
          rows: [
            for (final line in statement.lines) ...[
              DataRow(
                color: const {'total', 'cash_closing'}.contains(line.lineType)
                    ? WidgetStatePropertyAll(
                        theme.colorScheme.surfaceContainerHighest,
                      )
                    : null,
                cells: [
                  DataCell(
                    Padding(
                      padding: EdgeInsets.only(left: 16.0 * line.level),
                      child: Text(line.label, style: bold),
                    ),
                  ),
                  for (final i in statement.columns.indexed)
                    DataCell(
                      Text(
                        line.amounts.isEmpty
                            ? ''
                            : fmt.number(line.amounts[i.$1]),
                        style: bold,
                      ),
                    ),
                ],
              ),
              if (accounts)
                for (final a in line.accounts)
                  account(a, line.level + 1, line.code),
            ],
            if (statement.unassigned.isNotEmpty) ...[
              DataRow(
                cells: [
                  DataCell(Text(l.accReportUnassigned, style: bold)),
                  for (final _ in statement.columns) const DataCell(Text('')),
                ],
              ),
              for (final a in statement.unassigned) account(a, 1, ''),
            ],
            // A cash flow statement starts with it.
            if (statement.kind != 'cash_flow')
              DataRow(
                key: const ValueKey('acc-report-ledger-result'),
                cells: [
                  DataCell(Text(l.accReportLedgerResult, style: bold)),
                  for (final v in statement.result)
                    DataCell(Text(fmt.number(v), style: bold)),
                ],
              ),
          ],
        ),
        if (statement.unassigned.isNotEmpty)
          Padding(
            padding: const EdgeInsets.only(top: 12),
            child: Text(
              l.accReportUnassignedHint,
              style: TextStyle(color: theme.colorScheme.error),
            ),
          ),
      ],
    );
  }
}

class _TrialBalanceTable extends StatelessWidget {
  const _TrialBalanceTable({required this.balance});

  final TrialBalance balance;

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    return _Table(
      key: const ValueKey('acc-report-table'),
      columns: [
        DataColumn(label: Text(l.accAccount)),
        for (final h in [
          l.accReportOpening,
          l.accDebit,
          l.accCredit,
          l.accReportClosing,
        ])
          DataColumn(label: Text(h), numeric: true),
      ],
      rows: [
        for (final a in balance.lines)
          DataRow(
            key: ValueKey('acc-report-account-${a.accountId}'),
            onSelectChanged: (_) => _openLedger(
              context,
              a.accountId,
              from: balance.fromDate,
              to: balance.toDate,
            ),
            cells: [
              DataCell(Text('${a.code}  ${a.name}')),
              for (final v in [a.opening, a.debit, a.credit, a.closing])
                DataCell(Text(_amount(v))),
            ],
          ),
      ],
    );
  }
}

/// Budget against actual, with the entries behind each account.
class _BudgetTable extends StatelessWidget {
  const _BudgetTable({required this.report});

  final BudgetReport report;

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final theme = Theme.of(context);
    final bold = theme.textTheme.bodyMedium?.copyWith(
      fontWeight: FontWeight.bold,
    );
    final perValue = report.dimensionId != null;
    List<DataCell> cells(BudgetAmounts a, {TextStyle? style}) => [
      for (final v in [a.budget, a.actual, a.difference])
        DataCell(
          Text(style == null ? _amount(v) : fmt.number(v), style: style),
        ),
      DataCell(
        Text(
          a.percentage == null ? '' : '${fmt.number(a.percentage)} %',
          style: style,
        ),
      ),
    ];
    List<DataRow> totals(String key, BudgetReportTotals t) => [
      for (final (id, name, amounts) in [
        ('income', l.accBudgetIncome, t.income),
        ('expense', l.accBudgetExpense, t.expense),
        ('result', l.accBudgetResult, t.result),
      ])
        DataRow(
          key: ValueKey('acc-budget-report-$key-$id'),
          color: WidgetStatePropertyAll(
            theme.colorScheme.surfaceContainerHighest,
          ),
          cells: [
            DataCell(Text(name, style: bold)),
            ...cells(amounts, style: bold),
          ],
        ),
    ];
    DataRow heading(String text) => DataRow(
      cells: [
        DataCell(Text(text, style: bold)),
        for (var i = 0; i < 4; i++) const DataCell(Text('')),
      ],
    );
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(
          '${report.budgetName} (${budgetStatusLabel(l, report.budgetStatus)})',
          key: const ValueKey('acc-budget-report-name'),
        ),
        const SizedBox(height: 8),
        _Table(
          key: const ValueKey('acc-report-table'),
          columns: [
            DataColumn(label: Text(report.currency)),
            for (final h in [
              l.accBudget,
              l.accBudgetActual,
              l.accBudgetDifference,
              l.accBudgetPercentage,
            ])
              DataColumn(label: Text(h), numeric: true),
          ],
          rows: [
            for (final g in report.groups) ...[
              if (perValue) heading(g.analyticName ?? l.accReportWithoutValue),
              for (final x in g.lines)
                DataRow(
                  key: ValueKey(
                    'acc-budget-report-${g.analyticAccountId ?? ''}-${x.code}',
                  ),
                  onSelectChanged: (_) => _openLedger(
                    context,
                    x.accountId,
                    from: report.fromDate,
                    to: report.toDate,
                    analytic: g.analyticAccountId,
                    withoutClosing: true,
                    withoutDimension: g.analyticAccountId == null
                        ? report.dimensionId
                        : null,
                  ),
                  cells: [
                    DataCell(
                      Padding(
                        padding: const EdgeInsets.only(left: 16),
                        child: Text('${x.code}  ${x.name}'),
                      ),
                    ),
                    ...cells(x.amounts),
                  ],
                ),
              if (perValue) ...totals(g.analyticAccountId ?? '', g.totals),
            ],
            if (perValue) heading(l.total),
            ...totals('total', report.totals),
          ],
        ),
      ],
    );
  }
}

/// What is left of the budget per project or other value, after what was booked and ordered.
class _OrderBudgetTable extends StatelessWidget {
  const _OrderBudgetTable({required this.report});

  final OrderBudgetReport report;

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    final error = TextStyle(color: Theme.of(context).colorScheme.error);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(
          '${report.budgetName} (${budgetStatusLabel(l, report.budgetStatus)})',
          key: const ValueKey('acc-budget-report-name'),
        ),
        const SizedBox(height: 4),
        Text(l.accOrderBudgetHint),
        const SizedBox(height: 8),
        if (report.rows.isEmpty)
          Text(l.accOrderBudgetEmpty)
        else
          _Table(
            key: const ValueKey('acc-report-table'),
            columns: [
              DataColumn(
                label: Text('${report.dimensionName} (${report.currency})'),
              ),
              for (final h in [
                l.accBudget,
                l.accBudgetActual,
                l.accOrderBudgetReceived,
                l.accOrderBudgetOpen,
                l.accOrderBudgetAvailable,
              ])
                DataColumn(label: Text(h), numeric: true),
            ],
            rows: [
              for (final r in report.rows)
                DataRow(
                  key: ValueKey('acc-order-budget-${r.analyticAccountId}'),
                  cells: [
                    DataCell(Text(r.name)),
                    for (final v in [r.budget, r.actual, r.received, r.open])
                      DataCell(Text(_amount(v))),
                    DataCell(
                      Text(
                        fmt.number(r.available),
                        style: r.available.startsWith('-') ? error : null,
                      ),
                    ),
                  ],
                ),
            ],
          ),
      ],
    );
  }
}

class _VatTable extends StatelessWidget {
  const _VatTable({required this.query, required this.vat});

  final ReportQuery query;
  final VatReport vat;

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    DataRow row(
      String key,
      String name,
      List<String> amounts, {
      String? tag,
      String? account,
    }) => DataRow(
      key: ValueKey('acc-vat-$key'),
      onSelectChanged: (_) => showDialog<void>(
        context: context,
        builder: (_) => _VatLinesDialog(
          title: name,
          query: (report: query, tag: tag, account: account),
        ),
      ),
      cells: [
        DataCell(Text(name)),
        for (final v in amounts) DataCell(Text(_amount(v))),
      ],
    );
    List<DataColumn> columns(String first) => [
      DataColumn(label: Text(first)),
      for (final h in [l.accDebit, l.accCredit, l.accReportBalance])
        DataColumn(label: Text(h), numeric: true),
    ];
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(l.accReportVatHint),
        const SizedBox(height: 8),
        if (vat.grids.isEmpty)
          Text(l.accReportNoGrids)
        else
          _Table(
            key: const ValueKey('acc-report-table'),
            columns: columns(l.accReportGrid),
            rows: [
              for (final g in vat.grids)
                row(g.tag, g.tag, [g.debit, g.credit, g.balance], tag: g.tag),
            ],
          ),
        if (vat.untagged.isNotEmpty) ...[
          const SizedBox(height: 16),
          Text(
            l.accReportWithoutGrid,
            style: Theme.of(context).textTheme.titleMedium,
          ),
          Text(l.accReportWithoutGridHint),
          _Table(
            columns: columns(l.accAccount),
            rows: [
              for (final a in vat.untagged)
                row(a.code, '${a.code}  ${a.name}', [
                  a.debit,
                  a.credit,
                  a.balance,
                ], account: a.accountId),
            ],
          ),
        ],
      ],
    );
  }
}

/// Asks what goes in the file for Intervat besides the figures.
class _IntervatDialog extends StatefulWidget {
  const _IntervatDialog({required this.vatReturn});

  /// The VAT return has more to say than the listings.
  final bool vatReturn;

  @override
  State<_IntervatDialog> createState() => _IntervatDialogState();
}

class _IntervatDialogState extends State<_IntervatDialog> {
  final _replaces = TextEditingController();
  bool _refund = false;
  bool _noListing = false;

  @override
  void dispose() {
    _replaces.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    return AlertDialog(
      title: Text(l.accReportIntervat),
      scrollable: true,
      content: SizedBox(
        width: 480,
        child: Column(
          mainAxisSize: MainAxisSize.min,
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(l.accIntervatHint),
            if (widget.vatReturn) ...[
              CheckboxListTile(
                key: const ValueKey('acc-intervat-refund'),
                contentPadding: EdgeInsets.zero,
                title: Text(l.accIntervatRefund),
                value: _refund,
                onChanged: (v) => setState(() => _refund = v ?? false),
              ),
              CheckboxListTile(
                key: const ValueKey('acc-intervat-no-listing'),
                contentPadding: EdgeInsets.zero,
                title: Text(l.accIntervatNoListing),
                value: _noListing,
                onChanged: (v) => setState(() => _noListing = v ?? false),
              ),
            ],
            const SizedBox(height: 12),
            TextField(
              key: const ValueKey('acc-intervat-replaces'),
              controller: _replaces,
              decoration: InputDecoration(
                labelText: l.accIntervatReplaces,
                helperText: l.accIntervatReplacesHint,
                helperMaxLines: 3,
              ),
            ),
          ],
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(context),
          child: Text(l.cancel),
        ),
        FilledButton(
          key: const ValueKey('acc-intervat-make'),
          onPressed: () => Navigator.pop(context, <String, dynamic>{
            if (_refund) 'refund': true,
            if (_noListing) 'no_client_listing': true,
            if (_replaces.text.trim().isNotEmpty)
              'replaces': _replaces.text.trim(),
          }),
          child: Text(l.accIntervatMake),
        ),
      ],
    );
  }
}

/// Something to look at before a return or listing is filed.
class _Problem extends StatelessWidget {
  const _Problem({required this.code, required this.message});

  final String code;
  final String message;

  @override
  Widget build(BuildContext context) => ListTile(
    key: ValueKey('acc-belgian-vat-problem-$code'),
    contentPadding: EdgeInsets.zero,
    leading: Icon(
      Icons.warning_amber,
      color: Theme.of(context).colorScheme.error,
    ),
    title: Text(message),
  );
}

/// The customers of a listing with their amounts. A customer opens when the user may see it.
class _ListingTable extends ConsumerWidget {
  const _ListingTable({
    required this.hint,
    required this.problems,
    required this.columns,
    required this.rows,
    required this.total,
  });

  final String hint;
  final List<ListingProblem> problems;

  /// Headings, and whether the column is an amount.
  final List<(String, bool)> columns;

  /// The customer and its cells.
  final List<(String, List<String>)> rows;
  final List<String> total;

  /// More customers than this are for a spreadsheet.
  static const _shown = 500;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = context.l10n;
    final open = can(ref, 'customers.read');
    const bold = TextStyle(fontWeight: FontWeight.bold);
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(hint),
        const SizedBox(height: 8),
        for (final p in problems) _Problem(code: p.code, message: p.message),
        if (rows.length > _shown) Text(l.accReportTruncated(_shown)),
        if (rows.isEmpty)
          Text(l.accReportListingEmpty)
        else
          _Table(
            key: const ValueKey('acc-report-table'),
            columns: [
              for (final (label, numeric) in columns)
                DataColumn(label: Text(label), numeric: numeric),
            ],
            rows: [
              for (final (customer, cells) in rows.take(_shown))
                DataRow(
                  onSelectChanged: open
                      ? (_) => context.push('/customers/$customer')
                      : null,
                  cells: [for (final c in cells) DataCell(Text(c))],
                ),
              DataRow(
                cells: [for (final c in total) DataCell(Text(c, style: bold))],
              ),
            ],
          ),
      ],
    );
  }
}

/// The yearly listing of customers with a Belgian VAT number.
class _ClientListingTable extends StatelessWidget {
  const _ClientListingTable({required this.listing});

  final ClientListing listing;

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    return _ListingTable(
      hint: l.accReportClientListingHint,
      problems: listing.problems,
      columns: [
        (l.vatNumber, false),
        (l.customer, false),
        (l.accReportTurnover, true),
        (l.accReportVatAmount, true),
      ],
      rows: [
        for (final x in listing.lines)
          (
            x.customerId,
            [x.vatNumber, x.name, fmt.number(x.turnover), fmt.number(x.vat)],
          ),
      ],
      total: [
        '',
        l.total,
        fmt.number(listing.turnover),
        fmt.number(listing.vat),
      ],
    );
  }
}

/// The listing of customers with a VAT number of another EU country.
class _IntraEuListingTable extends StatelessWidget {
  const _IntraEuListingTable({required this.listing});

  final IntraEuListing listing;

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    return _ListingTable(
      hint: l.accReportIntraEuListingHint,
      problems: listing.problems,
      columns: [
        (l.vatNumber, false),
        (l.customer, false),
        (l.accReportListingCode, false),
        (l.accReportCorrects, false),
        (l.amount, true),
      ],
      rows: [
        for (final x in listing.lines)
          (
            x.customerId,
            [
              x.vatNumber,
              x.name,
              x.code,
              x.corrects ?? '',
              fmt.number(x.amount),
            ],
          ),
      ],
      total: ['', l.total, '', '', fmt.number(listing.total)],
    );
  }
}

/// The grids of the Belgian VAT return, with what to look at before it is filed.
class _BelgianVatTable extends ConsumerWidget {
  const _BelgianVatTable({required this.query, required this.vatReturn});

  final ReportQuery query;
  final BelgianVatReturn vatReturn;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = context.l10n;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        Text(l.accReportBelgianVatHint),
        const SizedBox(height: 8),
        for (final p in vatReturn.problems)
          _Problem(code: p.code, message: p.message),
        if (vatReturn.grids.isEmpty)
          Text(l.accReportBelgianVatEmpty)
        else
          _Table(
            key: const ValueKey('acc-report-table'),
            columns: [
              DataColumn(label: Text(l.accReportGrid)),
              DataColumn(label: Text(l.description)),
              DataColumn(label: Text(l.amount), numeric: true),
            ],
            rows: [
              for (final g in vatReturn.grids)
                _row(context, ref, g, result: g.grid == '71' || g.grid == '72'),
            ],
          ),
      ],
    );
  }

  /// Shows the entries of a grid. One that is opened may be reversed there, so the figures are read
  /// again after it.
  Future<void> _open(
    BuildContext context,
    WidgetRef ref,
    BelgianVatGrid g,
  ) async {
    final entry = await showDialog<String>(
      context: context,
      builder: (_) => _BelgianVatLinesDialog(
        title: '${g.grid} ${g.name}',
        query: (report: query, grid: g.grid),
      ),
    );
    if (entry == null || !context.mounted) return;
    await context.push('/accounting/entries/$entry');
    if (!context.mounted) return;
    ref.invalidate(_belgianVatProvider);
    ref.invalidate(_belgianVatLinesProvider);
  }

  DataRow _row(
    BuildContext context,
    WidgetRef ref,
    BelgianVatGrid g, {
    required bool result,
  }) {
    final style = result ? const TextStyle(fontWeight: FontWeight.bold) : null;
    return DataRow(
      key: ValueKey('acc-belgian-vat-${g.grid}'),
      onSelectChanged: result ? null : (_) => _open(context, ref, g),
      cells: [
        DataCell(Text(g.grid, style: style)),
        DataCell(Text(g.name, style: style)),
        DataCell(Text(fmt.number(g.amount), style: style)),
      ],
    );
  }
}

/// The entries behind one grid of the Belgian VAT return, each with its share.
class _BelgianVatLinesDialog extends ConsumerWidget {
  const _BelgianVatLinesDialog({required this.title, required this.query});

  final String title;
  final ({ReportQuery report, String grid}) query;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = context.l10n;
    return AlertDialog(
      title: Text(title),
      content: SizedBox(
        width: 640,
        child: ref
            .watch(_belgianVatLinesProvider(query))
            .when(
              data: (r) => ListView(
                shrinkWrap: true,
                children: [
                  if (r.truncated) Text(l.accReportTruncated(r.lines.length)),
                  for (final x in r.lines)
                    ListTile(
                      key: ValueKey('acc-belgian-vat-entry-${x.entryId}'),
                      contentPadding: EdgeInsets.zero,
                      title: Text(
                        [
                          x.number,
                          x.reference,
                          x.memo,
                        ].where((s) => s.isNotEmpty).join(' · '),
                      ),
                      subtitle: Text(fmt.date(x.entryDate)),
                      trailing: Text(fmt.number(x.amount)),
                      onTap: () => Navigator.of(context).pop(x.entryId),
                    ),
                ],
              ),
              loading: () => const SizedBox(
                height: 80,
                child: Center(child: CircularProgressIndicator()),
              ),
              error: (e, _) => Text(errorMessage(e)),
            ),
      ),
      actions: [
        FilledButton(
          onPressed: () => Navigator.of(context).pop(),
          child: Text(l.close),
        ),
      ],
    );
  }
}

/// The lines behind one number of the VAT report. A line opens its entry.
class _VatLinesDialog extends ConsumerWidget {
  const _VatLinesDialog({required this.title, required this.query});

  final String title;
  final _VatLinesQuery query;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final l = context.l10n;
    return AlertDialog(
      title: Text(title),
      content: SizedBox(
        width: 640,
        child: ref
            .watch(_vatLinesProvider(query))
            .when(
              data: (r) => ListView(
                shrinkWrap: true,
                children: [
                  if (r.truncated) Text(l.accReportTruncated(r.lines.length)),
                  for (final x in r.lines)
                    ListTile(
                      key: ValueKey('acc-vat-line-${x.lineId}'),
                      contentPadding: EdgeInsets.zero,
                      title: Text(
                        [
                          x.number,
                          x.reference,
                          x.label,
                        ].where((s) => s.isNotEmpty).join(' · '),
                      ),
                      subtitle: Text(
                        '${fmt.date(x.entryDate)} · '
                        '${x.accountCode} ${x.accountName}',
                      ),
                      trailing: Text(
                        _amount(x.debit).isNotEmpty
                            ? '${l.accDebit} ${fmt.number(x.debit)}'
                            : '${l.accCredit} ${fmt.number(x.credit)}',
                      ),
                      onTap: () {
                        Navigator.of(context).pop();
                        context.push('/accounting/entries/${x.entryId}');
                      },
                    ),
                ],
              ),
              loading: () => const SizedBox(
                height: 80,
                child: Center(child: CircularProgressIndicator()),
              ),
              error: (e, _) => Text(errorMessage(e)),
            ),
      ),
      actions: [
        FilledButton(
          onPressed: () => Navigator.of(context).pop(),
          child: Text(l.close),
        ),
      ],
    );
  }
}
