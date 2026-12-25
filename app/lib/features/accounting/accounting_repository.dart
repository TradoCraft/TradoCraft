import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/api.dart';
import '../../framework/data/repository.dart';

/// Accounts of the chart over the generated accounting client. The API returns the whole chart,
/// so search and paging happen here; accounts are deactivated, never deleted.
class AccountRepository
    implements
        Repository<Account, String>,
        CreateSink<Account, AccountInput>,
        UpdateSink<Account, String, AccountInput> {
  const AccountRepository(this._client);
  final AccountingClient _client;

  /// The whole chart, by code. Filters: `kind` (one or more kinds), `active`.
  Future<List<Account>> all({String? q, bool? active}) =>
      _client.listAccounts(q: q, active: active);

  @override
  Future<Page<Account>> list(ListQuery query) async {
    final kinds = query.csv('kind')?.split(',').toSet();
    final all = await _client.listAccounts(
      q: query.q,
      active: query.flag('active'),
    );
    final matching = [
      for (final a in all)
        if (kinds == null || kinds.contains(a.kind)) a,
    ];
    final end = (query.offset + query.limit).clamp(0, matching.length);
    final start = query.offset.clamp(0, end);
    return Page(matching.sublist(start, end), total: matching.length);
  }

  @override
  Future<Account> get(String id) => _client.getAccount(id: id);

  @override
  Future<Account> create(AccountInput input) =>
      _client.createAccount(body: input);

  @override
  Future<Account> update(String id, AccountInput input) =>
      _client.updateAccount(id: id, body: input);

  /// The posted lines of the account with the running balance.
  /// With [analytic] only those on that analytic account, with [withoutDimension] only those
  /// without a value of that dimension; closing entries can be left out.
  Future<AccountLedger> ledger(
    String id, {
    DateTime? from,
    DateTime? to,
    String? analytic,
    String? withoutDimension,
    bool withoutClosing = false,
  }) => _client.accountLedger(
    id: id,
    from: from,
    to: to,
    analyticAccountId: analytic,
    withoutDimensionId: withoutDimension,
    withoutClosing: withoutClosing ? true : null,
  );
}

/// Journals over the generated accounting client (the API returns all of them).
class JournalRepository
    implements
        Repository<Journal, String>,
        CreateSink<Journal, JournalInput>,
        UpdateSink<Journal, String, JournalInput> {
  const JournalRepository(this._client);
  final AccountingClient _client;

  /// Every journal, active or not.
  Future<List<Journal>> all() => _client.listJournals();

  @override
  Future<Page<Journal>> list(ListQuery query) async {
    final q = query.q?.toLowerCase();
    final active = query.flag('active');
    final matching = [
      for (final j in await _client.listJournals())
        if ((q == null ||
                j.code.toLowerCase().contains(q) ||
                j.name.toLowerCase().contains(q)) &&
            (active == null || j.active == active))
          j,
    ];
    final end = (query.offset + query.limit).clamp(0, matching.length);
    final start = query.offset.clamp(0, end);
    return Page(matching.sublist(start, end), total: matching.length);
  }

  @override
  Future<Journal> get(String id) async {
    final all = await _client.listJournals();
    return all.firstWhere((j) => j.id == id);
  }

  @override
  Future<Journal> create(JournalInput input) =>
      _client.createJournal(body: input);

  @override
  Future<Journal> update(String id, JournalInput input) =>
      _client.updateJournal(id: id, body: input);
}

/// Journal entries over the generated accounting client. Filters: `status`, `journal_id`.
class JournalEntryRepository
    implements
        ListSource<JournalEntrySummary>,
        GetSource<JournalEntry, String>,
        CreateSink<JournalEntry, JournalEntryInput>,
        UpdateSink<JournalEntry, String, JournalEntryInput>,
        DeleteSink<String> {
  const JournalEntryRepository(this._client);
  final AccountingClient _client;

  @override
  Future<Page<JournalEntrySummary>> list(ListQuery query) async {
    final page = await _client.listEntries(
      q: query.q,
      status: query.csv('status'),
      journalId: query.csv('journal_id'),
      accountId: query.csv('account_id'),
      offset: query.offset,
      limit: query.limit,
    );
    return Page(page.items, total: page.total);
  }

  @override
  Future<JournalEntry> get(String id) => _client.getEntry(id: id);

  @override
  Future<JournalEntry> create(JournalEntryInput input) =>
      _client.createEntry(body: input);

  @override
  Future<JournalEntry> update(String id, JournalEntryInput input) =>
      _client.updateEntry(id: id, body: input);

  @override
  Future<void> delete(String id, {int? version}) =>
      _client.deleteEntry(id: id, version: version);

  /// Posts a draft: it is numbered and can no longer change.
  Future<JournalEntry> post(String id, int version) => _client.postEntry(
    id: id,
    body: PostInput(version: version),
  );

  /// Reverses a posted entry with a new posted entry; returns the reversal.
  Future<JournalEntry> reverse(String id, {DateTime? date, String? memo}) =>
      _client.reverseEntry(
        id: id,
        body: ReverseEntryInput(date: date, memo: memo),
      );
}

/// The categories of fixed assets (the API returns all of them).
class AssetCategoryRepository
    implements
        CreateSink<AssetCategory, AssetCategoryInput>,
        UpdateSink<AssetCategory, String, AssetCategoryInput>,
        DeleteSink<String> {
  const AssetCategoryRepository(this._client);
  final AccountingClient _client;

  Future<List<AssetCategory>> all() => _client.listAssetCategories();

  @override
  Future<AssetCategory> create(AssetCategoryInput input) =>
      _client.createAssetCategory(body: input);

  @override
  Future<AssetCategory> update(String id, AssetCategoryInput input) =>
      _client.updateAssetCategory(id: id, body: input);

  @override
  Future<void> delete(String id) => _client.deleteAssetCategory(id: id);
}

/// Fixed assets over the generated accounting client. Filters: `status`, `category_id`.
class AssetRepository
    implements
        ListSource<Asset>,
        GetSource<AssetDetail, String>,
        CreateSink<AssetDetail, AssetInput>,
        UpdateSink<AssetDetail, String, AssetInput>,
        DeleteSink<String> {
  const AssetRepository(this._client);
  final AccountingClient _client;

  @override
  Future<Page<Asset>> list(ListQuery query) async {
    final page = await _client.listAssets(
      q: query.q,
      status: query.csv('status'),
      categoryId: query.csv('category_id'),
      offset: query.offset,
      limit: query.limit,
    );
    return Page(page.items, total: page.total);
  }

  @override
  Future<AssetDetail> get(String id) => _client.getAsset(id: id);

  @override
  Future<AssetDetail> create(AssetInput input) =>
      _client.createAsset(body: input);

  @override
  Future<AssetDetail> update(String id, AssetInput input) =>
      _client.updateAsset(id: id, body: input);

  @override
  Future<void> delete(String id) => _client.deleteAsset(id: id);

  /// Fixes what the asset cost; [date] is for the entry that moves its value, if there is one.
  Future<AssetDetail> activate(String id, int version, {DateTime? date}) =>
      _client.activateAsset(
        id: id,
        body: ActivateAssetInput(version: version, entryDate: date),
      );

  Future<AssetDetail> toDraft(String id, {DateTime? date}) =>
      _client.assetToDraft(
        id: id,
        body: UndoAssetInput(date: date),
      );

  /// Takes back the last month that is posted.
  Future<AssetDetail> undoDepreciation(String id, {DateTime? date}) =>
      _client.undoAssetDepreciation(
        id: id,
        body: UndoAssetInput(date: date),
      );

  /// What a sale or disposal would book.
  Future<DisposalPreview> previewDisposal(
    String id,
    DateTime day, {
    required String proceeds,
  }) =>
      _client.previewAssetDisposal(id: id, disposedOn: day, proceeds: proceeds);

  /// Takes the asset out of the books with its profit or loss.
  Future<AssetDetail> dispose(String id, DisposeAssetInput input) =>
      _client.disposeAsset(id: id, body: input);

  Future<AssetDetail> undoDisposal(String id, {DateTime? date}) =>
      _client.undoAssetDisposal(
        id: id,
        body: UndoAssetInput(date: date),
      );
}

/// Budgets (the API returns all of them). Filter: `status`.
class BudgetRepository
    implements
        ListSource<Budget>,
        GetSource<BudgetDetail, String>,
        CreateSink<BudgetDetail, NewBudgetInput>,
        UpdateSink<Budget, String, BudgetInput>,
        DeleteSink<String> {
  const BudgetRepository(this._client);
  final AccountingClient _client;

  @override
  Future<Page<Budget>> list(ListQuery query) async {
    final q = query.q?.toLowerCase();
    final status = query.csv('status')?.split(',').toSet();
    final matching = [
      for (final b in await _client.listBudgets())
        if ((q == null ||
                b.name.toLowerCase().contains(q) ||
                b.fiscalYearName.toLowerCase().contains(q)) &&
            (status == null || status.contains(b.status)))
          b,
    ];
    final end = (query.offset + query.limit).clamp(0, matching.length);
    final start = query.offset.clamp(0, end);
    return Page(matching.sublist(start, end), total: matching.length);
  }

  @override
  Future<BudgetDetail> get(String id) => _client.getBudget(id: id);

  @override
  Future<BudgetDetail> create(NewBudgetInput input) =>
      _client.createBudget(body: input);

  @override
  Future<Budget> update(String id, BudgetInput input) =>
      _client.updateBudget(id: id, body: input);

  @override
  Future<void> delete(String id) => _client.deleteBudget(id: id);

  /// From then on it does not change, and the reports of its year use it.
  Future<Budget> approve(String id, int version) => _client.approveBudget(
    id: id,
    body: BudgetStatusInput(version: version),
  );

  Future<Budget> toDraft(String id, int version) => _client.budgetToDraft(
    id: id,
    body: BudgetStatusInput(version: version),
  );

  Future<BudgetLine> addLine(String budget, BudgetLineInput input) =>
      _client.createBudgetLine(id: budget, body: input);

  Future<BudgetLine> updateLine(
    String budget,
    String line,
    BudgetLineInput input,
  ) => _client.updateBudgetLine(id: budget, lineId: line, body: input);

  Future<void> deleteLine(String budget, String line) =>
      _client.deleteBudgetLine(id: budget, lineId: line);
}

final budgetRepositoryProvider = Provider<BudgetRepository>(
  (ref) => BudgetRepository(ref.watch(apiProvider).accounting),
);

final assetCategoryRepositoryProvider = Provider<AssetCategoryRepository>(
  (ref) => AssetCategoryRepository(ref.watch(apiProvider).accounting),
);

final assetRepositoryProvider = Provider<AssetRepository>(
  (ref) => AssetRepository(ref.watch(apiProvider).accounting),
);

final assetCategoriesProvider = FutureProvider.autoDispose<List<AssetCategory>>(
  (ref) => ref.watch(assetCategoryRepositoryProvider).all(),
);

final accountRepositoryProvider = Provider<AccountRepository>(
  (ref) => AccountRepository(ref.watch(apiProvider).accounting),
);

final journalRepositoryProvider = Provider<JournalRepository>(
  (ref) => JournalRepository(ref.watch(apiProvider).accounting),
);

final journalEntryRepositoryProvider = Provider<JournalEntryRepository>(
  (ref) => JournalEntryRepository(ref.watch(apiProvider).accounting),
);

/// Cost centres, projects and the values of other dimensions. The API returns all of them, so
/// search and paging happen here.
class AnalyticAccountRepository
    implements
        CreateSink<AnalyticAccount, AnalyticAccountInput>,
        UpdateSink<AnalyticAccount, String, AnalyticAccountInput> {
  const AnalyticAccountRepository(this._client);
  final AccountingClient _client;

  /// Filters: `dimension_id` (one or more), `active`. The search is in the code and the name.
  Future<Page<AnalyticAccount>> list(ListQuery query) async {
    final dimensions = query.csv('dimension_id')?.split(',').toSet();
    final q = query.q?.trim().toLowerCase() ?? '';
    final all = await _client.listAnalyticAccounts(
      active: query.flag('active'),
    );
    final matching = [
      for (final a in all)
        if ((dimensions == null || dimensions.contains(a.dimensionId)) &&
            '${a.code} ${a.name}'.toLowerCase().contains(q))
          a,
    ];
    final end = (query.offset + query.limit).clamp(0, matching.length);
    final start = query.offset.clamp(0, end);
    return Page(matching.sublist(start, end), total: matching.length);
  }

  @override
  Future<AnalyticAccount> create(AnalyticAccountInput input) =>
      _client.createAnalyticAccount(body: input);

  @override
  Future<AnalyticAccount> update(String id, AnalyticAccountInput input) =>
      _client.updateAnalyticAccount(id: id, body: input);
}

final analyticAccountRepositoryProvider = Provider<AnalyticAccountRepository>(
  (ref) => AnalyticAccountRepository(ref.watch(apiProvider).accounting),
);
