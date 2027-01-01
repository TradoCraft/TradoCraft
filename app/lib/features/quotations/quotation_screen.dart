import 'dart:async';

import 'package:decimal/decimal.dart';
import 'package:dio/dio.dart';
import 'package:material_ui/material_ui.dart';
import 'package:flutter/services.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:go_router/go_router.dart';

import '../../framework/components/chatter/chatter_panel.dart';
import '../../framework/components/chatter/chatter_repository.dart';
import '../../app/api.dart';
import '../../core/theme/tokens.dart';
import '../../app/shortcuts/actions.dart';
import '../../app/shortcuts/preferences_dialog.dart'
    show effectiveAutosaveMinutesProvider;
import '../../app/shortcuts/registry.dart';
import '../../app/workspace.dart' show TabScope;
import '../../shared/grid_key_nav.dart';
import '../../shared/actions.dart';
import '../../shared/decimal_field.dart';
import '../../shared/format.dart';
import '../../shared/line_date_field.dart';
import '../../framework/form/many2one_field.dart';
import '../../framework/form/record_form_controller.dart';
import '../../framework/form/record_form_view.dart';
import '../../shared/sales_hints.dart';
import '../../shared/options_chooser.dart';
import '../../shared/sub_item_chooser.dart';
import '../../shared/power_grid_field.dart';
import '../../shared/remark_history.dart';
import '../../l10n/l10n.dart';
import '../../shared/app_icons.dart';
import '../../shared/load_failed.dart';
import '../opportunities/baseline_section.dart';
import '../todo/object_todos_button.dart';
import 'quotation_product_picker.dart';
import 'quotation_repository.dart';
import '../tutorial/targets.dart';
import '../../shared/file_export.dart';

/// An editable line of a draft. Prices are never computed here: they come from
/// the server's pricing preview, matched by position.
class _Line {
  _Line(
    this.product, {
    String quantity = '1',
    String discount = '0',
    String price = '',
    this.description,
    String? productionRemark,
    String customerRemark = '',
    this.customerRemarkLanguage,
    this.favoriteItemId,
    this.section,
    this.comment,
    this.parent,
    this.percentOfParent,
    this.percentBase,
    DateTime? deliveryDate,
  }) : deliveryDate = ValueNotifier(deliveryDate),
       quantity = DecimalInputController(text: quantity),
       discount = DecimalInputController(
         text: discount,
         scale: 2,
         percentagePoints: true,
       ),
       price = DecimalInputController(text: price),
       // A new line starts with the product's default production remark.
       productionRemark = TextEditingController(
         text: productionRemark ?? product.defaultProductionRemark ?? '',
       ),
       customerRemark = TextEditingController(text: customerRemark);

  /// Mutable: changing the main product of a line keeps the line and swaps the product.
  Product product;
  final DecimalInputController quantity;
  final DecimalInputController discount;

  /// Confirmed price of an indicative product; empty while unconfirmed.
  final DecimalInputController price;

  /// The stored name snapshot, re-sent as an override. Null lets the server name the line from
  /// its product in the customer's language (a new line, or a line whose product was changed).
  String? description;

  /// Internal remark for production (never printed for the customer) and the remark printed under
  /// the description.
  final TextEditingController productionRemark;
  final TextEditingController customerRemark;

  /// Not shown, kept as loaded: a save replaces all lines.
  final String? customerRemarkLanguage;
  final String? favoriteItemId;

  /// When this line is to be delivered; null: together with the order.
  final ValueNotifier<DateTime?> deliveryDate;

  /// The structure of a configured quotation, kept as it was loaded so that previews and saves
  /// send it back: section heading, comment, parent line and percent-of-parent pricing.
  final String? section;
  final String? comment;
  final _Line? parent;
  final String? percentOfParent;
  final PercentBase? percentBase;

  bool isDescendantOf(_Line other) {
    for (var p = parent; p != null; p = p.parent) {
      if (p == other) return true;
    }
    return false;
  }

  /// Depth below a top-level line: 0 for a normal line, 1 for an option of it, and so on.
  int get level => parent == null ? 0 : parent!.level + 1;

  bool get isNet => product.nonDiscountable;
  bool get isPriceOnRequest => product.priceOnRequest;

  /// Priced as a percentage of its parent: the server derives the price, so it is not editable
  /// and never sent as a unit price (even for a price-on-request product).
  bool get isPercent => percentOfParent != null;

  /// Whether the user enters this line's price: price on request and not derived from the parent.
  bool get hasConfirmablePrice => isPriceOnRequest && !isPercent;

  /// Section heading (a child line inherits its parent's) and comment, so that the same product
  /// in several sections can be told apart; null when there is neither.
  String? get sectionAndComment {
    String? section;
    for (_Line? l = this; l != null && section == null; l = l.parent) {
      final s = l.section?.trim();
      if (s != null && s.isNotEmpty) section = s;
    }
    final parts = [
      ?section,
      if (comment?.trim().isNotEmpty ?? false) comment!.trim(),
    ];
    return parts.isEmpty ? null : parts.join(' · ');
  }

  void dispose() {
    quantity.dispose();
    discount.dispose();
    price.dispose();
    productionRemark.dispose();
    customerRemark.dispose();
    deliveryDate.dispose();
  }
}

/// The editable lines of a saved draft, keeping sections, comments and the parent and
/// percent-of-parent structure of configured quotations (lines without a product, such as the
/// shipping line, are kept by the server and left out).
List<_Line> _linesFromQuotation(
  List<QuotationLine> lines,
  Map<String, Product> products,
) {
  final byPosition = <int, _Line>{};
  final out = <_Line>[];
  for (final l in lines) {
    if (l.productId == null) continue;
    final parent = l.parentPosition == null
        ? null
        : byPosition[l.parentPosition];
    final line = _Line(
      products[l.productId]!,
      quantity: editableDecimal(l.quantity),
      discount: editableDecimal(l.lineDiscountPercent),
      price:
          l.priceOnRequest &&
              l.priceConfirmed &&
              (parent == null || l.percentOfParent == null)
          ? editableDecimal(l.listUnitPrice)
          : '',
      description: l.description,
      productionRemark: l.productionRemark,
      customerRemark: l.customerRemark ?? '',
      customerRemarkLanguage: l.customerRemarkLanguage,
      favoriteItemId: l.favoriteItemId,
      deliveryDate: l.deliveryDate,
      section: l.section,
      comment: l.comment,
      parent: parent,
      percentOfParent: parent == null ? null : l.percentOfParent,
      percentBase: parent == null || l.percentBase == null
          ? null
          : PercentBase.fromJson(l.percentBase!),
    );
    byPosition[l.position] = line;
    out.add(line);
  }
  return out;
}

/// Create, edit (drafts), view and process a quotation.
class QuotationScreen extends ConsumerStatefulWidget {
  const QuotationScreen({
    super.key,
    this.id,
    this.customerId,
    this.opportunityId,
  });

  final String? id;

  /// Pre-selects the customer and opportunity of a new quotation.
  final String? customerId;
  final String? opportunityId;

  @override
  ConsumerState<QuotationScreen> createState() => _QuotationPageState();
}

class _QuotationPageState extends ConsumerState<QuotationScreen> {
  late String? _id = widget.id;
  Quotation? _q;
  Customer? _customer;
  late String? _opportunityId = widget.opportunityId;
  List<Opportunity> _opportunities = [];

  /// False until the opportunity list of the selected customer has been fetched.
  bool _opportunitiesLoaded = false;

  /// Generation of the opportunity lookup: a late answer for an earlier customer is ignored.
  int _oppSeq = 0;

  /// Rebuild the autocomplete after returning from the baseline editor so results are fresh.
  int _baselineRevision = 0;

  /// Price list date; null = the quote date (today for a new quotation).
  DateTime? _priceDate;
  final List<_Line> _lines = [];
  final _notes = TextEditingController();

  /// `installation` or `stock`; only editable while the quotation is a draft.
  String _purpose = 'installation';

  /// Delivery country (2 letters); empty = the customer's country, which the server fills in.
  final _country = TextEditingController();

  /// A specific power grid of the delivery country; null = any grid of that country.
  String? _gridId;

  /// Explicit VAT regime override; null = server auto-resolution.
  String? _vatRegimeOverride;

  /// Optional construction year of the site building for renovation VAT rules.
  final _buildingYear = TextEditingController();
  PricingPreview? _preview;
  String? _previewError;

  /// Active option catalogue per product id, fetched on demand and cached for this screen. A
  /// failed fetch is not cached (nothing is marked then).
  final Map<String, List<ProductOption>> _catalogues = {};

  /// Notes shown after a main product was changed (what was cleared, which options do not apply).
  final List<_SwapNotice> _notices = [];
  Timer? _debounce;
  Timer? _autosaveTimer;
  int? _autosaveMinutes;
  int _previewSeq = 0;

  /// Generation of the running [_load]: a load that is no longer current must not apply anything.
  int _loadSeq = 0;
  bool _loading = false;
  bool _missing = false;
  bool _changed = false;

  /// Busy flag, error line, conflict notice, live watcher and dirty flag (ADR 0085). Replaced when
  /// the screen is reused for another quotation.
  RecordFormController<Quotation> _form = _newForm();
  static RecordFormController<Quotation> _newForm() =>
      RecordFormController<Quotation>(versionOf: (q) => q.version);

  bool get _busy => _form.busy;
  String? get _error => _form.error;

  void _rebuild() {
    if (mounted) setState(() {});
  }

  TradocraftApi get _api => ref.read(apiProvider);
  QuotationRepository get _quotations => ref.read(quotationRepositoryProvider);

  /// The dropdown value: the linked opportunity once the list is known, null while loading.
  String? get _opportunityShown => _opportunitiesLoaded ? _opportunityId : null;
  bool get _editable => _id == null || _q?.status == QuotationStatus.draft;

  String? get _siteOpportunityId {
    final id = _opportunityShown;
    return _opportunities.any((opportunity) => opportunity.id == id)
        ? id
        : null;
  }

  Widget _siteBaselineButton(String opportunityId) => SmartButton(
    key: const ValueKey('quotation-site-baseline'),
    icon: AppIcons.checklist,
    label: context.l10n.baselineTitle,
    onPressed: () async {
      await showSiteBaseline(context, opportunityId: opportunityId);
      if (mounted && _editable) setState(() => _baselineRevision++);
    },
  );

  void _startWatcher() {
    final id = _id;
    if (id == null) return;
    _form.watch(ref, entityType: 'quotation', recordId: id);
  }

  @override
  void initState() {
    super.initState();
    _form.addListener(_rebuild);
    if (_id != null) {
      _load();
      _startWatcher();
    } else if (widget.customerId != null) {
      _api.crm
          .getCustomer(id: widget.customerId!)
          .then(
            _selectCustomer,
            onError: (Object e) {
              if (mounted) _form.error = errorMessage(e);
            },
          );
    }
  }

  /// The customer was erased: nothing to price or link until another one is chosen.
  void _clearCustomer() {
    _oppSeq++;
    setState(() {
      _customer = null;
      _opportunityId = null;
      _opportunities = [];
      _opportunitiesLoaded = false;
    });
    _refreshPreview();
  }

  /// Selects a customer and loads their open opportunities.
  Future<void> _selectCustomer(Customer c) async {
    final seq = ++_oppSeq;
    setState(() {
      _customer = c;
      // The previous customer's opportunities are not offered for the new one.
      _opportunitiesLoaded = false;
      _opportunities = [];
    });
    _refreshPreview();
    // Linking an opportunity is optional: without access to opportunities, quoting still works.
    final opportunities = await _api.crm
        .listOpportunities(customerId: c.id, open: true, limit: 100)
        .then((p) => p.items, onError: (Object _) => <Opportunity>[]);
    if (!mounted || seq != _oppSeq) return;
    // A linked opportunity that is no longer open (or beyond the first 100) must stay linked and
    // visible: fetch it instead of dropping the link.
    final linked = _opportunityId;
    Opportunity? extra;
    var drop = false;
    if (linked != null && !opportunities.any((o) => o.id == linked)) {
      try {
        final o = await _api.crm.getOpportunity(id: linked);
        if (o.customerId == c.id) {
          extra = o;
        } else {
          drop = true; // belongs to another customer
        }
      } catch (e) {
        drop = errorStatus(e) == 404;
      }
      if (!mounted || seq != _oppSeq) return;
    }
    setState(() {
      _opportunities = [...opportunities, ?extra];
      _opportunitiesLoaded = true;
      if (drop && _opportunityId == linked) {
        _opportunityId = null;
      } else if (_id == null &&
          _opportunityId != null &&
          _buildingYear.text.trim().isEmpty) {
        final opp = _opportunities
            .where((o) => o.id == _opportunityId)
            .firstOrNull;
        if (opp?.buildingConstructionYear != null) {
          _buildingYear.text = '${opp!.buildingConstructionYear}';
        }
      }
    });
    if (drop || (_id == null && _buildingYear.text.trim().isNotEmpty)) {
      _refreshPreview();
    }
  }

  /// The same screen object is reused for another quotation when its `id` changes (a tab that
  /// navigates from one quotation to the next, a revision replacing its predecessor): start over
  /// with the new one instead of showing the old lines under the new id.
  @override
  void didUpdateWidget(QuotationScreen old) {
    super.didUpdateWidget(old);
    if (widget.id == old.id || widget.id == _id) return;
    _debounce?.cancel();
    _autosaveTimer?.cancel();
    _autosaveMinutes = null;
    _previewSeq++;
    _oppSeq++;
    _loadSeq++;
    _form
      ..removeListener(_rebuild)
      ..dispose();
    _form = _newForm()..addListener(_rebuild);
    setState(() {
      for (final l in _lines) {
        l.dispose();
      }
      _lines.clear();
      _id = widget.id;
      _q = null;
      _customer = null;
      _opportunities = [];
      _opportunitiesLoaded = false;
      _opportunityId = widget.opportunityId;
      _priceDate = null;
      _notes.clear();
      _country.clear();
      _gridId = null;
      _vatRegimeOverride = null;
      _buildingYear.clear();
      _purpose = 'installation';
      _preview = null;
      _previewError = null;
      _catalogues.clear();
      _notices.clear();
      _changed = false;
      _loading = false;
    });
    _setDirty(false);
    if (_id != null) _load();
    _startWatcher();
  }

  bool _wasActive = true;

  /// Prices may have changed elsewhere (a price entered in another tab) while this tab was in
  /// the background: reprice the draft when the tab is shown again.
  @override
  void didChangeDependencies() {
    super.didChangeDependencies();
    final active = TabScope.activeOf(context);
    if (active && !_wasActive && _customer != null && !_loading) {
      WidgetsBinding.instance.addPostFrameCallback((_) {
        if (mounted) _refreshPreview();
      });
    }
    _wasActive = active;
  }

  @override
  void dispose() {
    _form
      ..removeListener(_rebuild)
      ..dispose();
    _debounce?.cancel();
    _autosaveTimer?.cancel();
    _autosaveMinutes = null;
    _scroll.dispose();
    _notes.dispose();
    _country.dispose();
    _buildingYear.dispose();
    for (final l in _lines) {
      l.dispose();
    }
    super.dispose();
  }

  Future<void> _load() async {
    if (_busy || _loading) return;
    final seq = ++_loadSeq;
    bool stale() => !mounted || seq != _loadSeq;
    setState(() => _loading = true);
    try {
      final q = await _quotations.get(_id!);
      if (stale()) return;
      if (q.status == QuotationStatus.draft) {
        final customer = await _api.crm.getCustomer(id: q.customerId);
        if (stale()) return;
        final ids = q.lines.map((l) => l.productId).whereType<String>().toSet();
        final products = <String, Product>{};
        for (final id in ids) {
          final product = await _api.products.getProduct(id: id);
          if (stale()) return;
          products[id] = product;
        }
        final lines = _linesFromQuotation(q.lines, products);
        setState(() {
          _customer = customer;
          _opportunityId = q.opportunityId;
          for (final l in _lines) {
            l.dispose();
          }
          _lines
            ..clear()
            ..addAll(lines);
          _notes.text = q.notes;
          _priceDate = q.priceDate;
          _purpose = q.purpose;
          _country.text = q.deliveryCountryCode ?? '';
          _gridId = q.powerGridId;
          _vatRegimeOverride = q.vatRegimeOverride;
          _buildingYear.text = q.buildingConstructionYear?.toString() ?? '';
        });
        _apply(q);
        // Also refreshes the preview (the lines are already set), so it is not called again here:
        // a second request would supersede the first and only repeat it.
        unawaited(_selectCustomer(customer));
        _loadCatalogues();
      } else {
        _apply(q);
      }
    } catch (e) {
      if (!stale()) {
        _form.error = errorMessage(e);
        setState(() => _missing = errorStatus(e) == 404);
      }
    } finally {
      if (!stale()) setState(() => _loading = false);
    }
  }

  /// Removes a line and its sub-lines (an option cannot stay without its parent).
  void _removeLine(_Line l) {
    _notices.removeWhere((n) => n.line == l);
    for (final c in _lines.where((c) => c.parent == l).toList()) {
      _removeLine(c);
    }
    _lines.remove(l);
    l.dispose();
  }

  /// Shows the loaded or saved quotation and clears the unsaved-edits mark.
  void _apply(Quotation q) {
    if (!mounted) return;
    TabScope.reportTitle(context, q.number);
    setState(() {
      _q = q;
      _id = q.id;
      _vatRegimeOverride = q.vatRegimeOverride;
      _buildingYear.text = q.buildingConstructionYear?.toString() ?? '';
    });
    _form.apply(q);
    // Loaded or saved: what is on screen is what the server has.
    _setDirty(false);
  }

  /// Unsaved edits: a tab asks before it closes while this is true.
  void _setDirty(bool dirty) {
    if (dirty) {
      _form.markDirty();
    } else if (!mounted) {
      return;
    } else {
      // A new controller starts clean; the view reports the change to the tab.
      TabScope.reportDirty(context, false);
    }
  }

  /// A remark or delivery date was changed while a save was running: its dialog can be open when
  /// an autosave starts, and the save no longer takes the change along.
  bool _editedDuringSave = false;

  void _onDialogEdit() {
    _changed = true;
    if (_form.busy) _editedDuringSave = true;
    _setDirty(true);
  }

  /// Builds the line inputs; returns null (and sets an error) if a field is invalid.
  List<QuotationLineInput>? _lineInputs() {
    final inputs = <QuotationLineInput>[];
    for (final (i, l) in _lines.indexed) {
      final qty = l.quantity.decimal;
      final disc = l.discount.text.trim().isEmpty ? '0' : l.discount.decimal;
      final price = l.hasConfirmablePrice && l.price.text.trim().isNotEmpty
          ? l.price.decimal
          : null;
      if (qty == null ||
          disc == null ||
          (l.hasConfirmablePrice &&
              l.price.text.trim().isNotEmpty &&
              price == null)) {
        _previewError = context.l10n.enterValidNumbersLine(i + 1);
        return null;
      }
      final parent = l.parent == null ? -1 : _lines.indexOf(l.parent!);
      inputs.add(
        QuotationLineInput(
          productId: l.product.id,
          quantity: qty,
          lineDiscountPercent: disc,
          description: l.description,
          unitPrice: price,
          productionRemark: l.productionRemark.text.trim(),
          customerRemark: l.customerRemark.text.trim(),
          customerRemarkLanguage: l.customerRemarkLanguage,
          favoriteItemId: l.favoriteItemId,
          deliveryDate: l.deliveryDate.value,
          section: l.section,
          comment: l.comment,
          parentPosition: parent < 0 ? null : parent + 1,
          percentOfParent: parent < 0 ? null : l.percentOfParent,
          percentBase: parent < 0 ? null : l.percentBase,
        ),
      );
    }
    return inputs;
  }

  /// The delivery country as typed: null when empty (the server defaults it) or incomplete.
  String? get _countryOrNull {
    final c = _country.text.trim().toUpperCase();
    return c.length == 2 ? c : null;
  }

  String get _defaultDeliveryCountry {
    final c = _customer;
    return c == null ? '' : defaultDeliveryCountry(c);
  }

  int? get _buildingYearOrNull {
    final t = _buildingYear.text.trim();
    if (t.isEmpty) return null;
    final v = int.tryParse(t);
    return (v != null && v >= 800 && v <= 2200) ? v : null;
  }

  String _vatRegimeLabel(AppLocalizations l, String regime) => switch (regime) {
    'domestic' => l.vatRegimeDomestic,
    'domestic_reverse_charge' => l.vatRegimeDomesticReverseCharge,
    'intra_eu' => l.vatRegimeIntraEu,
    'outside_eu' => l.vatRegimeOutsideEu,
    _ => regime,
  };

  void _onEdited() {
    _setDirty(true);
    _debounce?.cancel();
    _debounce = Timer(const Duration(milliseconds: 350), _refreshPreview);
  }

  Future<void> _refreshPreview() async {
    final seq = ++_previewSeq;
    final customer = _customer;
    _previewError = null;
    final inputs = _lineInputs();
    if (customer == null || inputs == null || inputs.isEmpty) {
      setState(() => _preview = null);
      return;
    }
    try {
      final p = await _api.sales.preview(
        body: PricingPreviewInput(
          customerId: customer.id,
          opportunityId: _opportunityId,
          quoteDate: _q?.quoteDate,
          priceDate: _priceDate,
          purpose: _purpose,
          deliveryCountryCode: _countryOrNull,
          powerGridId: _purpose == 'stock' ? null : _gridId,
          vatRegimeOverride: _vatRegimeOverride,
          buildingConstructionYear: _purpose == 'stock'
              ? null
              : _buildingYearOrNull,
          clearBuildingConstructionYear:
              _purpose != 'stock' && _buildingYear.text.trim().isEmpty
              ? true
              : null,
          // The saved draft, so that its quoted shipping cost is part of the totals.
          quotationId: _editable ? _id : null,
          lines: inputs,
        ),
      );
      if (mounted && seq == _previewSeq) setState(() => _preview = p);
    } catch (e) {
      if (mounted && seq == _previewSeq) {
        setState(() {
          _preview = null;
          _previewError = errorMessage(e);
        });
      }
    }
  }

  Future<void> _run(Future<void> Function() action) async {
    if (_loading) return;
    final ok = await _form.run(() async {
      await action();
      return null;
    });
    if (ok) _changed = true;
  }

  Future<void> _save() async {
    if (_loading) return;
    final form = _form;
    final id = _id;
    final saved = await form.save((expectedVersion) async {
      _editedDuringSave = false;
      final inputs = _lineInputs();
      if (_customer == null || inputs == null || inputs.isEmpty) {
        throw context.l10n.chooseCustomerAndLine;
      }
      final country = _country.text.trim();
      if (country.isNotEmpty && country.length != 2) {
        throw context.l10n.deliveryCountryInvalid;
      }
      final yearText = _purpose == 'stock' ? '' : _buildingYear.text.trim();
      final buildingYear = _purpose == 'stock' ? null : _buildingYearOrNull;
      if (yearText.isNotEmpty && buildingYear == null) {
        throw context.l10n.buildingConstructionYearError;
      }
      final body = QuotationInput(
        customerId: _customer!.id,
        opportunityId: _opportunityId,
        priceDate: _priceDate,
        purpose: _purpose,
        deliveryCountryCode: _countryOrNull,
        powerGridId: _purpose == 'stock' ? null : _gridId,
        // "Any grid" replacing a stored grid must be said explicitly: omitting keeps the stored one.
        clearPowerGrid:
            _purpose != 'stock' && _gridId == null && _q?.powerGridId != null
            ? true
            : null,
        vatRegimeOverride: _vatRegimeOverride,
        clearVatRegimeOverride:
            _vatRegimeOverride == null && _q?.vatRegimeOverride != null
            ? true
            : null,
        buildingConstructionYear: buildingYear,
        clearBuildingConstructionYear:
            yearText.isEmpty &&
                (_purpose != 'stock' || _q?.buildingConstructionYear != null)
            ? true
            : null,
        notes: _notes.text,
        expectedVersion: expectedVersion,
        lines: inputs,
      );
      final q = id == null
          ? await _quotations.create(body)
          : await _quotations.update(id, body);
      if (!mounted || !identical(form, _form)) return q;
      _apply(q);
      _startWatcher();
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(content: Text(context.l10n.savedNumber(q.number))),
      );
      return q;
    });
    if (!mounted || !identical(form, _form) || saved == null) return;
    _changed = true;
    if (_editedDuringSave) _setDirty(true);
  }

  Future<void> _transition(Future<Quotation> Function(String id) call) =>
      _run(() async => _apply(await call(_id!)));

  /// Sends the draft. While the shipping cost is still to be quoted the server answers 409; people
  /// who may override that (logistics) are offered "send anyway", others see the message.
  Future<void> _send(bool canOverride) async {
    // The server sends the stored version: save the edits on screen first, and send nothing when
    // that fails (the error or conflict notice is shown and the edits stay).
    if (_form.dirty) {
      await _save();
      if (!mounted || _form.dirty || _form.error != null) return;
    }
    // Sending is never blocked by marked options; the user is only told afterwards.
    final marked = _markedCount;
    await _doSend(canOverride);
    if (marked > 0 && mounted && _q?.status == QuotationStatus.sent) {
      ScaffoldMessenger.of(context).showSnackBar(
        SnackBar(content: Text(context.l10n.sentWithNotApplicable(marked))),
      );
    }
  }

  Future<void> _doSend(bool canOverride) => _run(() async {
    try {
      _apply(await _api.sales.sendQuotation(id: _id!));
    } on DioException catch (e) {
      if (e.response?.statusCode != 409 ||
          !canOverride ||
          _q?.shippingStatus != 'pending') {
        rethrow;
      }
      if (!mounted) return;
      final ok = await showDialog<bool>(
        context: context,
        builder: (context) => AlertDialog(
          title: Text(context.l10n.sendAnyway),
          content: Text(context.l10n.sendAnywayHelp(errorMessage(e))),
          actions: [
            TextButton(
              onPressed: () => Navigator.pop(context, false),
              child: Text(context.l10n.cancel),
            ),
            FilledButton(
              onPressed: () => Navigator.pop(context, true),
              child: Text(context.l10n.sendAnyway),
            ),
          ],
        ),
      );
      if (ok != true) rethrow;
      _apply(await _api.sales.sendQuotation(id: _id!, overrideShipping: true));
    }
  });

  /// Turns this sent or accepted revision into a sales order and opens it.
  Future<void> _convert() async {
    final reference = await askText(
      context,
      title: context.l10n.convertToOrder,
      label: context.l10n.customerReference,
    );
    if (reference == null) return;
    await _run(() async {
      final order = await _api.sales.convert(
        id: _id!,
        body: ConvertInput(
          customerReference: reference.trim().isEmpty ? null : reference.trim(),
        ),
      );
      if (mounted) context.pushReplacement('/orders/${order.order.id}');
    });
  }

  /// Shows what today's prices would change, then lets the user keep or update the prices.
  Future<void> _revise() async {
    final pricing = await showDialog<RevisionPricing>(
      context: context,
      builder: (_) => RevisionDialog(quotation: _q!),
    );
    if (pricing == null) return;
    await _run(() async {
      final rev = await _api.sales.reviseQuotation(
        id: _id!,
        body: ReviseInput(pricing: pricing),
      );
      if (mounted) context.pushReplacement('/quotations/${rev.id}');
    });
  }

  Future<void> _pickPriceDate() async {
    final d = await showDatePicker(
      context: context,
      helpText: context.l10n.priceListValidOn,
      initialDate: _priceDate ?? _q?.quoteDate ?? DateTime.now(),
      firstDate: DateTime(2000),
      lastDate: DateTime(2100),
    );
    if (d == null) return;
    setState(() => _priceDate = d);
    _setDirty(true);
    _refreshPreview();
  }

  Future<void> _pdf() => _run(() async {
    final q = _q!;
    final bytes = await downloadBytes(
      ref.read(dioProvider),
      '/api/v1/quotations/${q.id}/pdf',
    );
    if (!mounted) return;
    await saveExport(
      context,
      ref,
      '${q.number}-r${q.revision}.pdf',
      Uint8List.fromList(bytes),
    );
  });

  void _close() {
    if (context.canPop()) {
      context.pop(_changed);
    } else {
      context.go('/quotations');
    }
  }

  void _syncAutosaveTimer(int minutes) {
    if (_autosaveMinutes == minutes) return;
    _autosaveMinutes = minutes;
    _autosaveTimer?.cancel();
    _autosaveTimer = null;
    if (minutes <= 0) return;
    _autosaveTimer = Timer.periodic(
      Duration(minutes: minutes),
      (_) => _autosaveIfReady(),
    );
  }

  void _autosaveIfReady() {
    if (!mounted || _loading || _form.busy || !_form.dirty) return;
    if (_q != null && _q!.status != QuotationStatus.draft) return;
    if (_customer == null || _lines.isEmpty) return;
    unawaited(_save());
  }

  @override
  Widget build(BuildContext context) {
    _syncAutosaveTimer(ref.watch(effectiveAutosaveMinutesProvider));
    final canWrite =
        ref.watch(meProvider).value?.permissions.contains('quotations.write') ??
        false;
    final theme = Theme.of(context);
    final q = _q;
    if (q == null && _id != null && !_loading && _error != null) {
      return Scaffold(
        body: LoadFailedView(
          message: _error!,
          leaveTo: '/quotations',
          notFound: _missing,
          todoKind: TodoLinkKind.quotation,
          todoId: _id,
        ),
      );
    }
    final page = Scaffold(
      body: _loading
          ? const Center(child: CircularProgressIndicator())
          : RecordFormView<Quotation>(
              // A reset replaces the controller; the view starts over with it.
              key: ObjectKey(_form),
              controller: _form,
              title: q == null
                  ? context.l10n.newQuotation
                  : '${q.number}  rev. ${q.revision}',
              onBack: _close,
              onReload: _load,
              scrollController: _scroll,
              titleExtras: [
                if (q != null)
                  ObjectTodosButton(
                    kind: TodoLinkKind.quotation,
                    id: q.id,
                    label: q.number,
                  ),
              ],
              actions: _actions(canWrite),
              statusBar: _statusBar(q),
              smartButtons: _smartButtons(q, canWrite),
              beforeSheet: q == null ? const [] : _shippingBanner(q),
              chatterBeside: false,
              chatter: q == null
                  ? null
                  : ChatterPanel(
                      kind: ChatterKind.quotation,
                      recordId: q.id,
                      recordLabel: q.number,
                      customerId: q.customerId,
                      refresh: _form.chatterTick,
                    ),
              body: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: [
                  if (_editable && canWrite)
                    ..._editor(theme)
                  else if (q != null)
                    ..._readOnly(q, theme),
                ],
              ),
            ),
    );
    // Alt+L adds a line without the mouse: the cursor goes to the add-product picker.
    return ShortcutScope(
      actions: {
        ShortcutAction.addLine: _editable && canWrite && !_loading
            ? _focusAddProduct
            : null,
      },
      child: page,
    );
  }

  /// The picker under the lines table (a type-ahead field), so a line is added from the keyboard.
  final _addProductKey = GlobalKey();

  /// The scroll position of the page.
  final _scroll = ScrollController();

  /// Moves the cursor to the add-product picker.
  void _focusAddProduct() {
    final ctx = _addProductKey.currentContext;
    if (!mounted || ctx == null) return;
    EditableTextState? field;
    void visit(Element e) {
      if (field != null) return;
      if (e is StatefulElement && e.state is EditableTextState) {
        field = e.state as EditableTextState;
        return;
      }
      e.visitChildren(visit);
    }

    (ctx as Element).visitChildren(visit);
    field?.widget.focusNode.requestFocus();
    Scrollable.ensureVisible(ctx, duration: Duration.zero);
  }

  Widget _statusBar(Quotation? q) {
    final l = context.l10n;
    final status = q?.status.json ?? 'draft';
    return FormStatusBar(
      steps: [
        for (final v in const ['draft', 'sent', 'accepted'])
          FormStatusStep(v, l.quotationStatus(v)),
      ],
      current: status,
      offPathLabel: l.quotationStatus(status),
    );
  }

  /// The site baseline of the linked opportunity, editable or not.
  List<Widget> _smartButtons(Quotation? q, bool canWrite) {
    final opportunityId = _editable && canWrite
        ? _siteOpportunityId
        : q?.opportunityId;
    if (opportunityId == null || !can(ref, 'opportunities.read')) {
      return const [];
    }
    return [_siteBaselineButton(opportunityId)];
  }

  List<Widget> _actions(bool canWrite) {
    final q = _q;
    if (!canWrite) {
      return [
        if (q != null)
          OutlinedButton.icon(
            onPressed: _pdf,
            icon: const Icon(AppIcons.pictureAsPdf),
            label: const Text('PDF'),
          ),
      ];
    }
    final s = q?.status;
    return [
      if (_editable)
        TutorialTarget(
          id: 'quotation-save',
          child: FilledButton.icon(
            onPressed: _busy ? null : _save,
            icon: const Icon(AppIcons.save),
            label: Text(context.l10n.saveDraft),
          ),
        ),
      if (q != null)
        TutorialTarget(
          id: 'quotation-pdf',
          child: OutlinedButton.icon(
            onPressed: _busy ? null : _pdf,
            icon: const Icon(AppIcons.pictureAsPdf),
            label: const Text('PDF'),
          ),
        ),
      if (s == QuotationStatus.draft)
        TutorialTarget(
          id: 'quotation-send',
          child: OutlinedButton.icon(
            onPressed: _busy
                ? null
                : () => _send(canWrite && can(ref, 'shipping.manage')),
            icon: const Icon(AppIcons.send),
            label: Text(context.l10n.markAsSent),
          ),
        ),
      if (s == QuotationStatus.sent) ...[
        TutorialTarget(
          id: 'quotation-accept',
          child: OutlinedButton(
            onPressed: _busy
                ? null
                : () => _transition((id) => _api.sales.acceptQuotation(id: id)),
            child: Text(context.l10n.accepted),
          ),
        ),
        OutlinedButton(
          onPressed: _busy
              ? null
              : () => _transition((id) => _api.sales.rejectQuotation(id: id)),
          child: Text(context.l10n.rejected),
        ),
      ],
      if (s == QuotationStatus.sent || s == QuotationStatus.accepted)
        TutorialTarget(
          id: 'quotation-convert',
          child: FilledButton.icon(
            onPressed: _busy ? null : _convert,
            icon: const Icon(AppIcons.shoppingCartCheckout),
            label: Text(context.l10n.convertToOrder),
          ),
        ),
      if (s == QuotationStatus.sent || s == QuotationStatus.rejected)
        TutorialTarget(
          id: 'quotation-revise',
          child: OutlinedButton.icon(
            onPressed: _busy ? null : _revise,
            icon: const Icon(AppIcons.editNote),
            label: Text(context.l10n.newRevision),
          ),
        ),
    ];
  }

  List<Widget> _editor(ThemeData theme) {
    final preview = _preview;
    final q = _q;
    return [
      Row(
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Expanded(
            child: Many2OneField<Customer>(
              value: _customer,
              idOf: (c) => c.id,
              label: context.l10n.customer,
              display: (c) =>
                  '${c.code} · ${c.name}'
                  '${c.blocked == true ? ' (${context.l10n.custBlocked})' : ''}',
              search: (q) async =>
                  (await _api.crm.listCustomers(q: q, limit: 20)).items,
              enabled: !_busy,
              onChanged: (c) {
                _setDirty(true);
                if (c == null) {
                  _clearCustomer();
                } else {
                  _selectCustomer(c);
                }
              },
            ),
          ),
          const SizedBox(width: 16),
          if (_customer != null)
            Padding(
              padding: const EdgeInsets.only(top: 8),
              child: Text(
                '${context.l10n.zoneAndRebate(_customer!.priceZoneCode ?? '—', number(_customer!.discountPercent ?? '0'))}\n'
                '${_customer!.street}, ${_customer!.postalCode} ${_customer!.city}',
              ),
            ),
        ],
      ),
      if (_customer != null) ...[
        const SizedBox(height: 12),
        SizedBox(
          width: 520,
          child: DropdownButtonFormField<String?>(
            key: ValueKey('opp-${_customer!.id}-${_opportunities.length}'),
            // The value must be among the items: null while the list is loading.
            initialValue: _opportunityShown,
            isExpanded: true,
            decoration: InputDecoration(
              labelText: context.l10n.opportunityOptional,
            ),
            items: [
              DropdownMenuItem<String?>(
                value: null,
                child: Text(context.l10n.none),
              ),
              for (final o in _opportunities)
                DropdownMenuItem<String?>(
                  value: o.id,
                  child: Text(
                    '${o.number} · ${o.title} (${context.l10n.opportunityStage(o.stage.json ?? '')})',
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                  ),
                ),
              // Linked but unreadable (e.g. no access): still shown, and kept on save.
              if (_opportunityShown != null &&
                  !_opportunities.any((o) => o.id == _opportunityShown))
                DropdownMenuItem<String?>(
                  value: _opportunityShown,
                  child: Text(
                    _opportunityShown!,
                    maxLines: 1,
                    overflow: TextOverflow.ellipsis,
                  ),
                ),
            ],
            onChanged: (v) {
              _setDirty(true);
              final opp = v == null
                  ? null
                  : _opportunities.where((o) => o.id == v).firstOrNull;
              setState(() {
                _opportunityId = v;
                if (_buildingYear.text.trim().isEmpty &&
                    opp?.buildingConstructionYear != null) {
                  _buildingYear.text = '${opp!.buildingConstructionYear}';
                }
              });
              _refreshPreview();
            },
          ),
        ),
      ],
      const SizedBox(height: 12),
      Wrap(
        spacing: 16,
        runSpacing: 8,
        crossAxisAlignment: WrapCrossAlignment.center,
        children: [
          Text(context.l10n.purpose),
          SegmentedButton<String>(
            key: const ValueKey('purpose'),
            showSelectedIcon: false,
            segments: [
              for (final p in const ['installation', 'stock'])
                ButtonSegment(
                  value: p,
                  label: Text(context.l10n.purposeName(p)),
                ),
            ],
            selected: {_purpose},
            onSelectionChanged: (s) {
              setState(() => _purpose = s.first);
              _setDirty(true);
              _refreshPreview();
            },
          ),
          SizedBox(
            width: 200,
            child: TextField(
              key: const ValueKey('deliveryCountry'),
              controller: _country,
              textCapitalization: TextCapitalization.characters,
              inputFormatters: [
                LengthLimitingTextInputFormatter(2),
                TextInputFormatter.withFunction(
                  (old, v) => v.copyWith(text: v.text.toUpperCase()),
                ),
              ],
              decoration: InputDecoration(
                labelText: context.l10n.deliveryCountry,
                hintText: _customer == null
                    ? null
                    : context.l10n.deliveryCountryDefault(
                        _defaultDeliveryCountry,
                      ),
              ),
              onChanged: (_) {
                // A grid belongs to one country.
                setState(() => _gridId = null);
                _onEdited();
              },
            ),
          ),
          _gridField(),
          SizedBox(
            key: const ValueKey('vat-regime-override'),
            width: 240,
            child: DropdownButtonFormField<String?>(
              key: ValueKey('vat-regime-val-$_vatRegimeOverride'),
              initialValue: _vatRegimeOverride,
              isExpanded: true,
              decoration: InputDecoration(
                labelText: context.l10n.vatRegimeOverride,
              ),
              items: [
                DropdownMenuItem<String?>(
                  value: null,
                  child: Text(context.l10n.vatRegimeAuto),
                ),
                for (final r in const [
                  'domestic',
                  'domestic_reverse_charge',
                  'intra_eu',
                  'outside_eu',
                ])
                  DropdownMenuItem<String?>(
                    value: r,
                    child: Text(_vatRegimeLabel(context.l10n, r)),
                  ),
              ],
              onChanged: _busy
                  ? null
                  : (v) {
                      setState(() => _vatRegimeOverride = v);
                      _setDirty(true);
                      _refreshPreview();
                    },
            ),
          ),
          if (_purpose == 'installation')
            SizedBox(
              width: 210,
              child: TextField(
                key: const ValueKey('buildingConstructionYear'),
                controller: _buildingYear,
                enabled: !_busy,
                keyboardType: TextInputType.number,
                decoration: InputDecoration(
                  labelText: context.l10n.buildingConstructionYear,
                  hintText: context.l10n.buildingConstructionYearHint,
                ),
                onChanged: (_) => _onEdited(),
              ),
            ),
        ],
      ),
      const SizedBox(height: 12),
      Wrap(
        spacing: 12,
        crossAxisAlignment: WrapCrossAlignment.center,
        children: [
          Text(
            context.l10n.priceListOf(
              date(
                preview?.priceDate ??
                    _priceDate ??
                    _q?.quoteDate ??
                    DateTime.now(),
              ),
            ),
          ),
          TextButton.icon(
            onPressed: _pickPriceDate,
            icon: const Icon(AppIcons.history),
            label: Text(context.l10n.useAnotherPriceListDate),
          ),
        ],
      ),
      if ((preview?.unconfirmedLines ?? 0) > 0)
        MaterialBanner(
          leading: const Icon(AppIcons.info),
          content: Text(
            context.l10n.priceOnRequestToEnter(preview!.unconfirmedLines),
          ),
          actions: const [SizedBox.shrink()],
        ),
      const SizedBox(height: Space.md),
      const Divider(height: 1),
      const SizedBox(height: Space.lg),
      for (final n in _notices) _swapNotice(theme, n),
      _linesTable(
        theme,
        rows: [
          for (final (i, l) in _lines.indexed)
            _TableRow(
              code: l.product.code,
              level: l.level,
              description: l.description ?? l.product.name,
              detail: [
                ?l.sectionAndComment,
                // With the remarks open below the line, the date is there.
                if (_singleLineItems) ?_deliveryDetail(l.deliveryDate.value),
              ].join('\n'),
              quantity: _numField(
                l.quantity,
                l.product.unit,
                semanticLabel: context.l10n.quantity,
              ),
              listPrice: l.hasConfirmablePrice
                  ? _numField(
                      l.price,
                      '€',
                      semanticLabel: context.l10n.listPrice,
                      hint: number(
                        preview?.lines.elementAtOrNull(i)?.listUnitPrice,
                      ),
                      label: l.price.text.trim().isEmpty
                          ? context.l10n.confirm
                          : null,
                    )
                  : Text(
                      money(preview?.lines.elementAtOrNull(i)?.listUnitPrice),
                    ),
              rebate: _rebateText(preview?.lines.elementAtOrNull(i)),
              discount: l.isNet
                  ? Text(context.l10n.pricingNet)
                  : _numField(
                      l.discount,
                      '%',
                      semanticLabel: context.l10n.lineDiscount,
                    ),
              netPrice: money(preview?.lines.elementAtOrNull(i)?.netUnitPrice),
              total: money(preview?.lines.elementAtOrNull(i)?.lineTotal),
              onRemove: () {
                setState(() => _removeLine(l));
                _setDirty(true);
                _refreshPreview();
              },
              onAddSub: l.isPercent ? null : () => _addSubItem(l),
              onChangeProduct: l.parent == null
                  ? () => _changeProduct(l)
                  : null,
              warning: _notOffered(l)
                  ? context.l10n.optionNotOffered(l.parent!.product.code)
                  : null,
              remarkKey: l.product.id,
              hasRemarks:
                  l.customerRemark.text.trim().isNotEmpty ||
                  l.productionRemark.text.trim().isNotEmpty ||
                  l.deliveryDate.value != null,
              onRemarks: _singleLineItems ? () => _openRemarksDialog(l) : null,
              extra: _singleLineItems ? null : _remarkFields(l),
            ),
          // Added by logistics (no product); the server keeps it, so it is never sent back. Once the
          // preview is there its lines (which carry the same shipping line) decide, like its totals.
          for (final l
              in (preview?.lines ?? q?.lines ?? const <QuotationLine>[]).where(
                (l) => l.productId == null,
              ))
            _lineRow(l, _q?.currency ?? 'EUR'),
        ],
      ),
      const SizedBox(height: 8),
      Align(
        alignment: Alignment.centerLeft,
        child: SizedBox(
          key: _addProductKey,
          width: 420,
          child: KeyedSubtree(
            key: ValueKey((_siteOpportunityId, _baselineRevision)),
            child: _productPicker(
              key: const ValueKey('quotation-add-product-picker'),
              label: context.l10n.addProduct,
              clearOnSelect: true,
              onSelected: _addProduct,
            ),
          ),
        ),
      ),
      if (_previewError != null)
        Padding(
          padding: const EdgeInsets.only(top: 8),
          child: Text(
            _previewError!,
            style: TextStyle(color: theme.colorScheme.error),
          ),
        ),
      const SizedBox(height: 8),
      _hints(
        preview?.warnings ?? q?.warnings ?? const [],
        preview?.suggestions ?? q?.suggestions ?? const [],
        editable: true,
      ),
      const SizedBox(height: 8),
      if (preview != null)
        _totals(
          theme,
          preview.subtotal,
          preview.vatGroups,
          preview.total,
          'EUR',
          vatRegime: preview.vatRegime ?? _q?.vatRegime,
        ),
      const SizedBox(height: 16),
      TextField(
        controller: _notes,
        enabled: !_form.busy,
        maxLines: 3,
        onChanged: (_) => _setDirty(true),
        decoration: InputDecoration(labelText: context.l10n.notes),
      ),
    ];
  }

  /// The grid choice, only when the delivery country has several active grids.
  Widget _gridField() {
    if (_purpose == 'stock') return const SizedBox.shrink();
    return PowerGridField(
      country: _countryOrNull ?? _defaultDeliveryCountry,
      selectedId: _gridId,
      onChanged: (v) {
        setState(() => _gridId = v);
        _setDirty(true);
        _refreshPreview();
      },
    );
  }

  /// Warnings and suggestions; none for stock, and suggestions already on the quotation are left
  /// out. In the editor each suggestion can be added as a line.
  Widget _hints(
    List<SalesWarning> warnings,
    List<SalesSuggestion> suggestions, {
    required bool editable,
  }) {
    if (_purpose == 'stock' && editable) return const SizedBox.shrink();
    final present = {for (final l in _lines) l.product.id};
    return SalesHints(
      warnings: warnings,
      suggestions: [
        for (final s in suggestions)
          if (!present.contains(s.productId)) s,
      ],
      onAdd: editable ? _addSuggestion : null,
    );
  }

  /// Appends a quantity-1 line for the product, then its options: the required ones are added as
  /// option lines right away and the optional ones are offered in a dialog. The preview prices them.
  Future<void> _addProduct(Product p) async {
    final line = _Line(p);
    setState(() => _lines.add(line));
    _setDirty(true);
    _refreshPreview();
    List<ProductOption> options;
    try {
      options = (await _api.products.listOptions(id: p.id))
          .where((o) => o.active && o.optionActive)
          .toList();
    } catch (_) {
      // Options are a convenience: a failed lookup never blocks adding the product.
      return;
    }
    if (mounted) setState(() => _catalogues[p.id] = options);
    if (options.isEmpty || !mounted || !_lines.contains(line)) return;
    final optional = options.where((o) => !o.requiredValue).toList();
    var chosen = options.where((o) => o.requiredValue).toList();
    if (optional.isNotEmpty) {
      final picked = await showOptionsChooser(
        context,
        product: p,
        options: options,
      );
      // Dismissing the dialog adds the product with its required options only.
      chosen = picked ?? chosen;
      if (!mounted || !_lines.contains(line)) return;
    }
    await _addOptionLines(line, chosen);
  }

  /// Adds the [chosen] options as child lines after the parent and the sub-lines it already has,
  /// then reprices.
  Future<void> _addOptionLines(_Line line, List<ProductOption> chosen) async {
    if (chosen.isEmpty) return;
    try {
      final products = [
        for (final o in chosen)
          await _api.products.getProduct(id: o.optionProductId),
      ];
      if (!mounted || !_lines.contains(line)) return;
      final parentQty = line.quantity.decimal;
      setState(() {
        // After the parent and the options it already has.
        var at = _lines.indexOf(line) + 1;
        while (at < _lines.length && _lines[at].isDescendantOf(line)) {
          at++;
        }
        for (final (i, o) in chosen.indexed) {
          final qty =
              (Decimal.parse(parentQty ?? '1') *
                      Decimal.parse(o.defaultQuantity))
                  .toString();
          _lines.insert(at++, _Line(products[i], quantity: qty, parent: line));
        }
      });
      _setDirty(true);
      _refreshPreview();
    } catch (e) {
      if (mounted) setState(() => _previewError = errorMessage(e));
    }
  }

  /// Opens the sub-item chooser for [parent]: its valid options with tick boxes, and a search
  /// for any other products (several can be ticked). The picks become sub-items below the parent,
  /// after the ones it already has. The preview prices them like any other line.
  Future<void> _addSubItem(_Line parent) async {
    List<ProductOption> options;
    try {
      options = (await _api.products.listOptions(id: parent.product.id))
          .where((o) => o.active && o.optionActive)
          .toList();
    } catch (_) {
      // Options are a convenience: the search still works without them.
      options = const [];
    }
    if (mounted && options.isNotEmpty) {
      setState(() => _catalogues[parent.product.id] = options);
    }
    if (!mounted || !_lines.contains(parent)) return;
    final picks = await showSubItemChooser(
      context,
      parent: parent.product,
      options: options,
      alreadyPresent: {
        for (final l in _lines)
          if (l.parent == parent) l.product.id,
      },
    );
    if (picks == null || picks.isEmpty || !mounted) return;
    try {
      final optionProducts = [
        for (final o in picks.options)
          await _api.products.getProduct(id: o.optionProductId),
      ];
      if (!mounted || !_lines.contains(parent)) return;
      final parentQty = Decimal.parse(parent.quantity.decimal ?? '1');
      setState(() {
        var at = _lines.indexOf(parent) + 1;
        while (at < _lines.length && _lines[at].isDescendantOf(parent)) {
          at++;
        }
        for (final (i, o) in picks.options.indexed) {
          final qty = (parentQty * Decimal.parse(o.defaultQuantity)).toString();
          _lines.insert(
            at++,
            _Line(optionProducts[i], quantity: qty, parent: parent),
          );
        }
        for (final p in picks.products) {
          _lines.insert(at++, _Line(p, parent: parent));
        }
      });
      _setDirty(true);
      _refreshPreview();
    } catch (e) {
      if (mounted) setState(() => _previewError = errorMessage(e));
    }
  }

  /// Fetches the option catalogues of every product that has sub-lines (cached; failures are
  /// ignored: without a catalogue nothing is marked).
  void _loadCatalogues() {
    final ids = {for (final l in _lines) ?l.parent?.product.id};
    for (final id in ids) {
      if (!_catalogues.containsKey(id)) _loadCatalogue(id);
    }
  }

  /// The active options of a product, cached; null when the lookup failed.
  Future<List<ProductOption>?> _loadCatalogue(String productId) async {
    try {
      final options = (await _api.products.listOptions(id: productId))
          .where((o) => o.active && o.optionActive)
          .toList();
      if (!mounted) return null;
      setState(() => _catalogues[productId] = options);
      return options;
    } catch (_) {
      return null;
    }
  }

  /// A sub-line whose product is not in the option catalogue of its parent: only judged while
  /// that catalogue is known and non-empty (a product without options leaves its sub-items free),
  /// and never for percent-of-parent lines.
  bool _notOffered(_Line l) {
    final parent = l.parent;
    if (parent == null || l.isPercent) return false;
    final catalogue = _catalogues[parent.product.id];
    if (catalogue == null || catalogue.isEmpty) return false;
    return !catalogue.any((o) => o.optionProductId == l.product.id);
  }

  List<_Line> _markedChildren(_Line main) => [
    for (final l in _lines)
      if (l.parent == main && _notOffered(l)) l,
  ];

  int get _markedCount => _lines.where(_notOffered).length;

  /// Picks another main product for [line] and swaps it in place. The structure, quantity,
  /// discount (unless the new product is net priced), section, comment and remarks stay; prices
  /// are never kept (the preview reprices) and the stored name is dropped so that the server names
  /// the line from the new product. Options stay too: the ones that do not apply are marked.
  Future<void> _changeProduct(_Line line) async {
    final p = await showDialog<Product>(
      context: context,
      builder: (dialogContext) => AlertDialog(
        key: const ValueKey('change-product-dialog'),
        title: Text(
          context.l10n.changeProductOf(
            '${line.product.code} · ${line.product.name}',
          ),
        ),
        content: SizedBox(
          width: 420,
          child: _productPicker(
            label: context.l10n.changeProductNew,
            onSelected: (product) => Navigator.pop(dialogContext, product),
          ),
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(dialogContext),
            child: Text(context.l10n.cancel),
          ),
        ],
      ),
    );
    if (p == null || !mounted || !_lines.contains(line)) return;
    if (p.id == line.product.id) return;
    final l10n = context.l10n;
    final notes = <String>[];
    setState(() {
      // An empty remark, or the old product's unedited default, becomes the new product's
      // default, so that the field shows what will be saved; a remark the user edited stays.
      final remark = line.productionRemark.text.trim();
      final oldDefault = line.product.defaultProductionRemark?.trim() ?? '';
      if (remark.isEmpty || remark == oldDefault) {
        line.productionRemark.text = p.defaultProductionRemark?.trim() ?? '';
      }
      line.product = p;
      // The server names the line from the new product, in the customer's language.
      line.description = null;
      line.price.text = '';
      if (p.nonDiscountable) {
        final d = Decimal.tryParse(
          parseDecimalInput(line.discount.text) ?? '0',
        );
        if (d != null && d != Decimal.zero) {
          notes.add(l10n.changeProductNetNote(p.code));
        }
        line.discount.text = '0';
      }
      if (line.hasConfirmablePrice) {
        notes.add(l10n.changeProductOnRequestNote(p.code));
      }
      _notices.removeWhere((n) => n.line == line);
      _notices.add(_SwapNotice(line, notes));
      _catalogues.remove(p.id);
    });
    _setDirty(true);
    _refreshPreview();
    final catalogue = await _loadCatalogue(p.id);
    if (catalogue == null || !mounted || !_lines.contains(line)) return;
    // Offer the options of the new product that are not on the line yet (required ones ticked).
    final present = {
      for (final l in _lines)
        if (l.parent == line) l.product.id,
    };
    final missing = catalogue
        .where((o) => !present.contains(o.optionProductId))
        .toList();
    if (missing.isEmpty) return;
    final picked = await showOptionsChooser(
      context,
      product: p,
      options: missing,
    );
    if (picked == null || !mounted || !_lines.contains(line)) return;
    await _addOptionLines(line, picked);
  }

  Widget _productPicker({
    Key? key,
    required String label,
    required ValueChanged<Product> onSelected,
    bool clearOnSelect = false,
  }) => QuotationProductPicker(
    key: key,
    api: _api,
    label: label,
    clearOnSelect: clearOnSelect,
    opportunityId:
        ref
                .read(meProvider)
                .value
                ?.permissions
                .contains('opportunities.read') ==
            true
        ? _siteOpportunityId
        : null,
    onSelected: onSelected,
  );

  /// The note under the table after a product change: what was cleared, and the options that do
  /// not apply to the new product, each with a Remove button (removal is always the user's act).
  Widget _swapNotice(ThemeData theme, _SwapNotice n) {
    final marked = _markedChildren(n.line);
    if (n.notes.isEmpty && marked.isEmpty) return const SizedBox.shrink();
    final scheme = theme.colorScheme;
    final style = TextStyle(color: scheme.onTertiaryContainer);
    return Card(
      key: ValueKey('swap-notice-${n.line.product.id}'),
      color: scheme.tertiaryContainer,
      margin: const EdgeInsets.only(bottom: 8),
      child: Padding(
        padding: const EdgeInsets.all(12),
        child: Row(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Icon(AppIcons.warningAmber, color: scheme.onTertiaryContainer),
            const SizedBox(width: 12),
            Expanded(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  for (final t in n.notes) Text(t, style: style),
                  if (marked.isNotEmpty) ...[
                    Text(
                      context.l10n.optionsNotApplicable(
                        marked.length,
                        n.line.product.code,
                      ),
                      style: style,
                    ),
                    Wrap(
                      spacing: 8,
                      children: [
                        for (final c in marked)
                          TextButton.icon(
                            key: ValueKey('remove-marked-${c.product.id}'),
                            onPressed: () {
                              setState(() => _removeLine(c));
                              _setDirty(true);
                              _refreshPreview();
                            },
                            icon: const Icon(AppIcons.close, size: 16),
                            label: Text(
                              context.l10n.removeNamedLine(c.product.code),
                            ),
                          ),
                      ],
                    ),
                  ],
                ],
              ),
            ),
            IconButton(
              tooltip: context.l10n.close,
              onPressed: () => setState(() => _notices.remove(n)),
              icon: const Icon(AppIcons.close),
            ),
          ],
        ),
      ),
    );
  }

  /// Appends a quantity-1 line for a suggested product; the preview then prices it.
  Future<void> _addSuggestion(SalesSuggestion s) async {
    try {
      final p = await _api.products.getProduct(id: s.productId);
      if (!mounted || _lines.any((l) => l.product.id == p.id)) return;
      await _addProduct(p);
    } catch (e) {
      if (mounted) setState(() => _previewError = errorMessage(e));
    }
  }

  /// A number input of a line. The column header is the only visible label, so [semanticLabel]
  /// gives the input the name screen readers (and browser tests) find it by.
  Widget _numField(
    DecimalInputController c,
    String suffix, {
    String? hint,
    String? label,
    String? semanticLabel,
  }) => SizedBox(
    width: 104,
    child: Semantics(
      label: semanticLabel,
      child: DecimalField(
        controller: c,
        textAlign: TextAlign.right,
        style: const TextStyle(fontFeatures: [FontFeature.tabularFigures()]),
        decoration: InputDecoration(
          suffixText: suffix,
          hintText: hint,
          labelText: label,
          floatingLabelBehavior: FloatingLabelBehavior.always,
        ),
        onChanged: (_) {
          _onEdited();
          if (label != null) setState(() {});
        },
      ),
    ),
  );

  /// "12 % family", "5 % general", "net".
  String _rebateText(QuotationLine? l) {
    if (l == null) return '';
    if (l.rebateSource == 'net') return 'net';
    return '${number(l.rebatePercent)} % ${context.l10n.rebateSource(l.rebateSource)}';
  }

  /// The two remark fields of an editable line, each with a button for the history of earlier
  /// remarks on this product.
  bool get _singleLineItems =>
      ref.watch(meProvider).value?.company.quotationSingleLineItems ?? true;

  Widget _remarkFields(_Line l, {bool padded = true}) {
    final l10n = context.l10n;
    Widget field(
      TextEditingController c,
      String kind,
      String label,
      String help, {
      bool expand = true,
    }) {
      final tf = Tooltip(
        message: help,
        waitDuration: const Duration(milliseconds: 600),
        child: TextField(
          key: ValueKey('$kind-remark-${l.product.id}'),
          controller: c,
          minLines: 1,
          maxLines: null,
          decoration: InputDecoration(
            isDense: true,
            labelText: label,
            suffixIcon: IconButton(
              key: ValueKey('$kind-remark-history-${l.product.id}'),
              tooltip: l10n.remarkHistory,
              icon: const Icon(AppIcons.history),
              onPressed: () => _pickRemark(l, kind, c),
            ),
          ),
          onChanged: (_) => _onDialogEdit(),
        ),
      );
      return expand ? Expanded(child: tf) : tf;
    }

    final deliveryDate = ValueListenableBuilder(
      valueListenable: l.deliveryDate,
      builder: (context, value, _) => InputDecorator(
        decoration: InputDecoration(
          isDense: true,
          labelText: l10n.lineDeliveryDate,
        ),
        child: LineDateField(
          key: ValueKey('delivery-date-${l.product.id}'),
          value: value,
          inherited: l10n.lineDeliveryAsOrder,
          onChanged: (d) {
            // The row shows the date too.
            setState(() => l.deliveryDate.value = d);
            _onDialogEdit();
          },
        ),
      ),
    );

    if (!padded) {
      return Column(
        mainAxisSize: MainAxisSize.min,
        children: [
          field(
            l.customerRemark,
            'customer',
            l10n.remarkCustomer,
            l10n.remarkCustomerHelp,
            expand: false,
          ),
          const SizedBox(height: 12),
          field(
            l.productionRemark,
            'production',
            l10n.remarkProduction,
            l10n.remarkProductionHelp,
            expand: false,
          ),
          const SizedBox(height: 12),
          deliveryDate,
        ],
      );
    }
    return Padding(
      padding: EdgeInsets.only(left: 124 + 16.0 * l.level, top: 4, bottom: 4),
      child: SizedBox(
        width: 1000 - 16.0 * l.level,
        child: Row(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            field(
              l.customerRemark,
              'customer',
              l10n.remarkCustomer,
              l10n.remarkCustomerHelp,
            ),
            const SizedBox(width: 12),
            field(
              l.productionRemark,
              'production',
              l10n.remarkProduction,
              l10n.remarkProductionHelp,
            ),
            const SizedBox(width: 12),
            SizedBox(width: 220, child: deliveryDate),
          ],
        ),
      ),
    );
  }

  Future<void> _openRemarksDialog(_Line l) => showDialog<void>(
    context: context,
    builder: (ctx) => AlertDialog(
      title: Text('${l.product.code} · ${context.l10n.remarks}'),
      content: SizedBox(width: 480, child: _remarkFields(l, padded: false)),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(ctx),
          child: Text(context.l10n.close),
        ),
      ],
    ),
  );

  Future<void> _openReadOnlyRemarksDialog(QuotationLine l) => showDialog<void>(
    context: context,
    builder: (ctx) => AlertDialog(
      title: Text('${l.productCode} · ${context.l10n.remarks}'),
      content: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          if (l.customerRemark?.isNotEmpty ?? false) Text(l.customerRemark!),
          if ((l.customerRemark?.isNotEmpty ?? false) &&
              (l.productionRemark?.isNotEmpty ?? false))
            const SizedBox(height: 8),
          if (l.productionRemark?.isNotEmpty ?? false)
            Text('${context.l10n.remarkProduction}: ${l.productionRemark}'),
        ],
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(ctx),
          child: Text(context.l10n.close),
        ),
      ],
    ),
  );

  /// Opens the history panel for a remark field and fills the field with the chosen text.
  Future<void> _pickRemark(
    _Line l,
    String kind,
    TextEditingController field,
  ) async {
    final customer = _customer;
    final text = await showRemarkHistory(
      context,
      title: context.l10n.remarkHistory,
      load: (scope) async {
        // The customer and language scopes need the customer of the quotation.
        if (scope != 'all' && customer == null) return const [];
        return _api.sales.remarkHistory(
          id: l.product.id,
          kind: kind,
          scope: scope,
          customerId: scope == 'customer' ? customer!.id : null,
          language: scope == 'language' ? customer!.language : null,
        );
      },
    );
    if (text == null || !mounted) return;
    setState(() => field.text = text);
    _onDialogEdit();
  }

  /// The remarks of a stored line, under its description (read-only view).
  Widget? _remarkText(QuotationLine l) {
    final lines = [
      if (l.customerRemark?.isNotEmpty ?? false) l.customerRemark!,
      if (l.productionRemark?.isNotEmpty ?? false)
        '${context.l10n.remarkProduction}: ${l.productionRemark}',
    ];
    if (lines.isEmpty) return null;
    return Padding(
      padding: const EdgeInsets.only(left: 100, bottom: 4),
      child: SizedBox(
        width: 740,
        child: Text(
          lines.join('\n'),
          key: ValueKey('remarks-${l.position}'),
          style: Theme.of(context).textTheme.bodySmall,
        ),
      ),
    );
  }

  /// Says when a line with a delivery date of its own is delivered.
  String? _deliveryDetail(DateTime? d) =>
      d == null ? null : context.l10n.lineDeliveryOn(date(d));

  /// Depth of a stored line below its parents.
  int _levelIn(List<QuotationLine> all, QuotationLine l) {
    var level = 0;
    var parent = l.parentPosition;
    while (parent != null && level <= all.length) {
      level++;
      parent = all
          .where((o) => o.position == parent)
          .firstOrNull
          ?.parentPosition;
    }
    return level;
  }

  _TableRow _lineRow(QuotationLine l, String currency, {int level = 0}) {
    final singleLine = _singleLineItems;
    final hasRemarks =
        (l.customerRemark?.isNotEmpty ?? false) ||
        (l.productionRemark?.isNotEmpty ?? false);
    return _TableRow(
      level: level,
      code: l.productCode,
      description: l.description,
      detail: _deliveryDetail(l.deliveryDate),
      remarkKey: 'ro-${l.position}',
      hasRemarks: hasRemarks,
      onRemarks: singleLine && hasRemarks
          ? () => _openReadOnlyRemarksDialog(l)
          : null,
      extra: singleLine ? null : _remarkText(l),
      quantity: Text('${number(l.quantity)} ${l.unit}'),
      listPrice: Text(money(l.listUnitPrice, currency: currency)),
      rebate: _rebateText(l),
      discount: Text(
        l.nonDiscountable
            ? context.l10n.pricingNet
            : '${number(l.lineDiscountPercent)} %',
      ),
      netPrice: money(l.netUnitPrice, currency: currency),
      total: money(l.lineTotal, currency: currency),
    );
  }

  /// Tells the salesperson that logistics still has to price the shipment (or has done so).
  List<Widget> _shippingBanner(Quotation q) {
    final pending = q.shippingStatus == 'pending';
    final quoted =
        q.shippingStatus == 'quoted' && q.status == QuotationStatus.draft;
    if (!pending && !quoted) return const [];
    return [
      MaterialBanner(
        key: const ValueKey('shipping-banner'),
        leading: const Icon(AppIcons.localShipping),
        content: Text(
          pending
              ? context.l10n.shippingPendingBanner
              : context.l10n.shippingQuotedBanner,
        ),
        actions: const [SizedBox.shrink()],
      ),
    ];
  }

  List<Widget> _readOnly(Quotation q, ThemeData theme) => [
    Text(q.customerName, style: theme.textTheme.titleMedium),
    Text(
      '${q.customerStreet}, ${q.customerPostalCode} ${q.customerCity} ${q.customerCountryCode}',
    ),
    Text(
      '${context.l10n.zoneAndRebate(q.priceZoneCode, number(q.customerDiscountPercent))} · '
      '${date(q.quoteDate)} – ${context.l10n.validUntil(date(q.validUntil))}',
    ),
    Wrap(
      children: [
        InfoItem(context.l10n.purpose, context.l10n.purposeName(q.purpose)),
        InfoItem(context.l10n.deliveryCountry, q.deliveryCountryCode ?? ''),
        InfoItem(
          context.l10n.vatRegime,
          _vatRegimeLabel(context.l10n, q.vatRegime),
        ),
        if (q.buildingConstructionYear != null)
          InfoItem(
            context.l10n.buildingConstructionYear,
            '${q.buildingConstructionYear}',
          ),
      ],
    ),
    if (q.priceDate != q.quoteDate)
      Text(
        context.l10n.pricedOnPriceListOf(date(q.priceDate)),
        style: TextStyle(color: theme.colorScheme.tertiary),
      ),
    if (q.opportunityId != null)
      Align(
        alignment: Alignment.centerLeft,
        child: Wrap(
          spacing: 8,
          runSpacing: 4,
          children: [
            TextButton.icon(
              icon: const Icon(AppIcons.trendingUp),
              label: Text(context.l10n.openOpportunity),
              onPressed: () =>
                  context.push('/opportunities/${q.opportunityId}'),
            ),
          ],
        ),
      ),
    // Only filled on the create and update responses; a plain GET has none.
    _hints(q.warnings, q.suggestions, editable: false),
    const SizedBox(height: 16),
    _linesTable(
      theme,
      rows: [
        for (final l in q.lines)
          _lineRow(l, q.currency, level: _levelIn(q.lines, l)),
      ],
    ),
    const SizedBox(height: 16),
    _totals(
      theme,
      q.subtotal,
      q.vatGroups,
      q.total,
      q.currency,
      vatRegime: q.vatRegime,
    ),
    if (q.notes.isNotEmpty) ...[
      const SizedBox(height: 16),
      Text(context.l10n.notes, style: theme.textTheme.labelLarge),
      Text(q.notes),
    ],
  ];

  Widget _linesTable(ThemeData theme, {required List<_TableRow> rows}) {
    const widths = [
      124.0,
      240.0,
      120.0,
      120.0,
      120.0,
      110.0,
      110.0,
      120.0,
      196.0,
    ];
    Widget cell(int i, Widget child, {bool right = false}) => SizedBox(
      width: widths[i],
      child: Align(
        alignment: right ? Alignment.centerRight : Alignment.centerLeft,
        child: right
            ? DefaultTextStyle.merge(
                style: const TextStyle(
                  fontFeatures: [FontFeature.tabularFigures()],
                ),
                child: child,
              )
            : child,
      ),
    );
    Text h(String s) => Text(
      s,
      style: theme.textTheme.labelLarge?.copyWith(
        color: theme.colorScheme.onSurfaceVariant,
      ),
    );
    final table = Container(
      decoration: BoxDecoration(
        color: theme.colorScheme.surface,
        borderRadius: Radii.medium,
        border: Border.all(color: theme.colorScheme.outlineVariant),
      ),
      clipBehavior: Clip.antiAlias,
      child: SingleChildScrollView(
        scrollDirection: Axis.horizontal,
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Container(
              color: theme.colorScheme.surfaceContainerHigh,
              padding: const EdgeInsets.symmetric(
                horizontal: Space.md,
                vertical: Space.sm + 2,
              ),
              child: Row(
                children: [
                  cell(0, h(context.l10n.code)),
                  cell(1, h(context.l10n.description)),
                  cell(2, h(context.l10n.quantity), right: true),
                  cell(3, h(context.l10n.listPrice), right: true),
                  cell(4, h(context.l10n.rebate), right: true),
                  cell(5, h(context.l10n.lineDiscount), right: true),
                  cell(6, h(context.l10n.netPrice), right: true),
                  cell(7, h(context.l10n.total), right: true),
                  SizedBox(width: widths[8]),
                ],
              ),
            ),
            const Divider(height: 1),
            for (final (idx, r) in rows.indexed) ...[
              if (idx > 0) const Divider(height: 1),
              Padding(
                padding: const EdgeInsets.symmetric(
                  horizontal: Space.md,
                  vertical: Space.xs + 2,
                ),
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Row(
                      children: [
                        cell(
                          0,
                          Padding(
                            padding: EdgeInsets.only(left: 16.0 * r.level),
                            child: Text(
                              r.code,
                              overflow: TextOverflow.ellipsis,
                            ),
                          ),
                        ),
                        cell(
                          1,
                          Padding(
                            padding: EdgeInsets.zero,
                            child: Row(
                              children: [
                                if (r.level > 0)
                                  Tooltip(
                                    message: context.l10n.optionLine,
                                    child: const Icon(
                                      AppIcons.subdirectoryArrowRight,
                                      size: 16,
                                    ),
                                  ),
                                Flexible(
                                  child: Column(
                                    crossAxisAlignment:
                                        CrossAxisAlignment.start,
                                    mainAxisSize: MainAxisSize.min,
                                    children: [
                                      Text(
                                        r.description,
                                        overflow: TextOverflow.ellipsis,
                                      ),
                                      if (r.detail?.isNotEmpty ?? false)
                                        Text(
                                          r.detail!,
                                          overflow: TextOverflow.ellipsis,
                                          style: theme.textTheme.bodySmall,
                                        ),
                                      if (r.warning != null)
                                        _notOfferedChip(theme, r.warning!),
                                    ],
                                  ),
                                ),
                              ],
                            ),
                          ),
                        ),
                        cell(2, r.quantity, right: true),
                        cell(3, r.listPrice, right: true),
                        cell(4, Text(r.rebate), right: true),
                        cell(5, r.discount, right: true),
                        cell(6, Text(r.netPrice), right: true),
                        cell(7, Text(r.total), right: true),
                        if (r.onRemove != null || r.onRemarks != null)
                          SizedBox(
                            width: widths[8],
                            child: Row(
                              mainAxisSize: MainAxisSize.min,
                              children: [
                                if (r.onRemarks != null)
                                  IconButton(
                                    key: ValueKey(
                                      'line-remarks-${r.remarkKey ?? ''}',
                                    ),
                                    tooltip: context.l10n.remarks,
                                    onPressed: r.onRemarks,
                                    icon: Icon(
                                      AppIcons.notes,
                                      color: r.hasRemarks
                                          ? theme.colorScheme.primary
                                          : null,
                                    ),
                                  ),
                                if (r.onChangeProduct != null)
                                  IconButton(
                                    tooltip: context.l10n.changeProduct,
                                    onPressed: r.onChangeProduct,
                                    icon: const Icon(AppIcons.swapHoriz),
                                  ),
                                if (r.onAddSub != null)
                                  IconButton(
                                    tooltip: context.l10n.addSubItem,
                                    onPressed: r.onAddSub,
                                    icon: const Icon(AppIcons.add),
                                  ),
                                if (r.onRemove != null)
                                  IconButton(
                                    tooltip: context.l10n.removeLine,
                                    onPressed: r.onRemove,
                                    icon: const Icon(AppIcons.close),
                                  ),
                              ],
                            ),
                          )
                        else
                          SizedBox(width: widths[8]),
                      ],
                    ),
                    if (r.extra != null) r.extra!,
                  ],
                ),
              ),
            ],
            if (rows.isEmpty)
              Padding(
                padding: const EdgeInsets.all(Space.md),
                child: Text(
                  context.l10n.noLines,
                  style: theme.textTheme.bodyMedium?.copyWith(
                    color: theme.colorScheme.onSurfaceVariant,
                  ),
                ),
              ),
          ],
        ),
      ),
    );
    // Spreadsheet keys inside the lines: arrows between lines, Ctrl+arrows to the ends.
    return GridKeyNav(child: table);
  }

  /// The mark of an option that its main product does not offer: gentle, theme-based colours
  /// (tertiary container), readable in light and dark.
  Widget _notOfferedChip(ThemeData theme, String text) {
    final scheme = theme.colorScheme;
    return Container(
      key: const ValueKey('not-offered'),
      margin: const EdgeInsets.only(top: 2),
      padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
      decoration: BoxDecoration(
        color: scheme.tertiaryContainer,
        borderRadius: BorderRadius.circular(4),
      ),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          Icon(
            AppIcons.warningAmber,
            size: 14,
            color: scheme.onTertiaryContainer,
          ),
          const SizedBox(width: 4),
          Flexible(
            child: Text(
              text,
              maxLines: 2,
              overflow: TextOverflow.ellipsis,
              style: theme.textTheme.bodySmall?.copyWith(
                color: scheme.onTertiaryContainer,
              ),
            ),
          ),
        ],
      ),
    );
  }

  Widget _totals(
    ThemeData theme,
    String subtotal,
    List<VatGroup> vat,
    String total,
    String currency, {
    String? vatRegime,
  }) => Align(
    alignment: Alignment.centerRight,
    child: SizedBox(
      width: 340,
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        children: [
          _totalRow(
            context.l10n.totalExclVat,
            money(subtotal, currency: currency),
          ),
          for (final g in vat)
            _totalRow(
              context.l10n.vatOn(
                number(g.vatRate),
                money(g.baseValue, currency: currency),
              ),
              money(g.vat, currency: currency),
            ),
          const Divider(),
          _totalRow(
            context.l10n.totalInclVat,
            money(total, currency: currency),
            style: theme.textTheme.titleMedium,
          ),
          if (vatRegime == 'domestic_reverse_charge')
            Padding(
              padding: const EdgeInsets.only(top: 8),
              child: Text(
                context.l10n.domesticReverseChargeNotice,
                style: theme.textTheme.bodySmall?.copyWith(
                  fontStyle: FontStyle.italic,
                  color: theme.colorScheme.onSurfaceVariant,
                ),
              ),
            ),
        ],
      ),
    ),
  );

  Widget _totalRow(String label, String value, {TextStyle? style}) {
    final tabular = (style ?? const TextStyle()).copyWith(
      fontFeatures: const [FontFeature.tabularFigures()],
    );
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 2),
      child: Row(
        children: [
          Expanded(child: Text(label, style: tabular)),
          Text(value, style: tabular),
        ],
      ),
    );
  }
}

class _TableRow {
  _TableRow({
    required this.code,
    required this.description,
    required this.quantity,
    required this.listPrice,
    required this.rebate,
    required this.discount,
    required this.netPrice,
    required this.total,
    this.onRemove,
    this.onAddSub,
    this.onChangeProduct,
    this.onRemarks,
    this.remarkKey,
    this.hasRemarks = false,
    this.warning,
    this.detail,
    this.extra,
    this.level = 0,
  });

  final String code;
  final String description;

  /// A second, smaller line under the description (section and comment).
  final String? detail;

  /// Shown under the row (remarks).
  final Widget? extra;

  /// Depth below a parent line (an option line is indented in the read-only view).
  final int level;
  final Widget quantity;
  final Widget listPrice;
  final String rebate;
  final Widget discount;
  final String netPrice;
  final String total;
  final VoidCallback? onRemove;

  /// Attaches a product below this line as a sub-item (null: not offered, e.g. percent lines).
  final VoidCallback? onAddSub;

  /// Swaps the main product of this line (null: not offered, e.g. on sub-lines).
  final VoidCallback? onChangeProduct;

  /// Opens the remarks dialog when items are shown on a single line.
  final VoidCallback? onRemarks;
  final String? remarkKey;
  final bool hasRemarks;

  /// Marks a sub-line that its parent product does not offer.
  final String? warning;
}

/// A note about a line whose main product was changed.
class _SwapNotice {
  _SwapNotice(this.line, this.notes);
  final _Line line;
  final List<String> notes;
}

/// Compares a quotation with today's prices and asks whether to keep or update them.
class RevisionDialog extends ConsumerWidget {
  const RevisionDialog({super.key, required this.quotation});
  final Quotation quotation;

  @override
  Widget build(BuildContext context, WidgetRef ref) {
    final theme = Theme.of(context);
    return AlertDialog(
      title: Text(context.l10n.newRevisionOf(quotation.number)),
      content: SizedBox(
        width: 760,
        child: FutureBuilder<RepricingComparison>(
          future: ref.read(apiProvider).sales.repricing(id: quotation.id),
          builder: (context, snap) {
            // The shipping disclosure comes from the quotation itself while the comparison is
            // loading or failed, so it is always in front of the user before they choose.
            if (snap.hasError) {
              return SingleChildScrollView(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    Text(
                      '${context.l10n.repricingFailed(errorMessage(snap.error!))}\n${context.l10n.canStillKeep}',
                    ),
                    ..._shippingNotes(context, null),
                  ],
                ),
              );
            }
            final c = snap.data;
            if (c == null) {
              return SingleChildScrollView(
                child: Column(
                  crossAxisAlignment: CrossAxisAlignment.start,
                  children: [
                    const SizedBox(
                      height: 80,
                      child: Center(child: CircularProgressIndicator()),
                    ),
                    ..._shippingNotes(context, null),
                  ],
                ),
              );
            }
            Text h(String s) => Text(s, style: theme.textTheme.labelLarge);
            return SingleChildScrollView(
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(
                    context.l10n.revisionPriceLists(
                      date(c.oldPriceDate),
                      date(c.newPriceDate),
                    ),
                  ),
                  const SizedBox(height: 12),
                  Table(
                    columnWidths: const {1: FlexColumnWidth()},
                    defaultColumnWidth: const IntrinsicColumnWidth(),
                    children: [
                      TableRow(
                        children: [
                          for (final t in [
                            context.l10n.code,
                            context.l10n.description,
                            context.l10n.agreed,
                            context.l10n.current,
                            context.l10n.difference,
                          ])
                            Padding(
                              padding: const EdgeInsets.all(6),
                              child: h(t),
                            ),
                        ],
                      ),
                      for (final l in c.lines)
                        TableRow(
                          children: [
                            Padding(
                              padding: const EdgeInsets.all(6),
                              child: Text(l.productCode),
                            ),
                            Padding(
                              padding: const EdgeInsets.all(6),
                              child: Text(
                                l.needsConfirmation
                                    ? context.l10n.priceOnRequestLine(
                                        l.description,
                                      )
                                    : l.description,
                              ),
                            ),
                            Padding(
                              padding: const EdgeInsets.all(6),
                              child: Text(
                                money(l.oldLineTotal),
                                textAlign: TextAlign.right,
                                style: const TextStyle(
                                  fontFeatures: [FontFeature.tabularFigures()],
                                ),
                              ),
                            ),
                            Padding(
                              padding: const EdgeInsets.all(6),
                              child: Text(
                                money(l.newLineTotal),
                                textAlign: TextAlign.right,
                                style: const TextStyle(
                                  fontFeatures: [FontFeature.tabularFigures()],
                                ),
                              ),
                            ),
                            Padding(
                              padding: const EdgeInsets.all(6),
                              child: Text(
                                money(l.difference),
                                textAlign: TextAlign.right,
                                style: _diffStyle(theme, l.difference),
                              ),
                            ),
                          ],
                        ),
                    ],
                  ),
                  const Divider(),
                  Text(
                    context.l10n.productsTotalChange(
                      money(c.oldSubtotal),
                      money(c.newSubtotal),
                      money(c.difference),
                    ),
                    style: theme.textTheme.titleSmall?.merge(
                      _diffStyle(theme, c.difference),
                    ),
                  ),
                  ..._shippingNotes(context, c),
                ],
              ),
            );
          },
        ),
      ),
      actions: [
        TextButton(
          onPressed: () => Navigator.pop(context),
          child: Text(context.l10n.cancel),
        ),
        TutorialTarget(
          id: 'quotation-revise-keep',
          child: OutlinedButton(
            onPressed: () => Navigator.pop(context, RevisionPricing.keep),
            child: Text(context.l10n.keepAgreedPrices),
          ),
        ),
        FilledButton(
          onPressed: () => Navigator.pop(context, RevisionPricing.current),
          child: Text(context.l10n.updateToCurrentPrices),
        ),
      ],
    );
  }

  /// The quotation's own shipping line (added by logistics, no product), if it has one.
  QuotationLine? get _shippingLine =>
      quotation.lines.where((l) => l.productId == null).firstOrNull;

  /// What happens to the shipping charge: reset with 'current' prices (new logistics quote
  /// needed), carried over with 'keep'. [c] is null while the comparison is unavailable; a
  /// comparison from an older server has no shipping fields, so the quotation decides.
  List<Widget> _shippingNotes(BuildContext context, RepricingComparison? c) {
    final line = _shippingLine;
    final requote = c?.shippingRequoteNeeded ?? (line != null);
    final charge = c?.oldShippingTotal ?? line?.lineTotal;
    final theme = Theme.of(context);
    final hasCharge = charge != null && (double.tryParse(charge) ?? 0) != 0;
    return [
      if (requote)
        Padding(
          key: const ValueKey('revision-shipping-reset'),
          padding: const EdgeInsets.only(top: 12),
          child: Container(
            padding: const EdgeInsets.all(12),
            decoration: BoxDecoration(
              color: theme.colorScheme.errorContainer,
              borderRadius: BorderRadius.circular(8),
            ),
            child: Row(
              crossAxisAlignment: CrossAxisAlignment.start,
              children: [
                Icon(
                  AppIcons.localShipping,
                  color: theme.colorScheme.onErrorContainer,
                ),
                const SizedBox(width: 12),
                Expanded(
                  child: Column(
                    crossAxisAlignment: CrossAxisAlignment.start,
                    children: [
                      if (hasCharge)
                        Text(
                          context.l10n.revisionShippingExisting(
                            money(charge, currency: quotation.currency),
                          ),
                          style: theme.textTheme.titleSmall?.copyWith(
                            color: theme.colorScheme.onErrorContainer,
                          ),
                        ),
                      Text(
                        context.l10n.revisionShippingReset,
                        style: TextStyle(
                          color: theme.colorScheme.onErrorContainer,
                        ),
                      ),
                    ],
                  ),
                ),
              ],
            ),
          ),
        ),
      if (line != null)
        Padding(
          key: const ValueKey('revision-shipping-kept'),
          padding: const EdgeInsets.only(top: 8),
          child: Text(
            context.l10n.revisionShippingKept(
              money(line.lineTotal, currency: quotation.currency),
            ),
            style: theme.textTheme.bodySmall,
          ),
        ),
    ];
  }

  static TextStyle _diffStyle(ThemeData theme, String value) {
    final v = double.tryParse(value) ?? 0;
    return TextStyle(
      color: v == 0
          ? null
          : v > 0
          ? theme.colorScheme.error
          : Colors.green.shade700,
      fontFeatures: const [FontFeature.tabularFigures()],
    );
  }
}

/// The country the server defaults an installation quotation of [c] to: the delivery country
/// only when the customer has a delivery address (a delivery line), else the main country. A
/// delivery country alone is no delivery address, as for the delivery note (ADR 0120).
String defaultDeliveryCountry(Customer c) {
  bool filled(String? v) => (v ?? '').trim().isNotEmpty;
  final delivery = c.deliveryCountryCode?.trim() ?? '';
  final hasAddress =
      filled(c.deliveryStreet) ||
      filled(c.deliveryPostalCode) ||
      filled(c.deliveryCity);
  return hasAddress && delivery.isNotEmpty ? delivery : c.countryCode;
}
