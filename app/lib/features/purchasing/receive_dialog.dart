import 'package:dio/dio.dart';
import 'package:material_ui/material_ui.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';

import '../../app/api.dart';
import '../../app/session.dart';
import '../../l10n/l10n.dart';
import '../../shared/decimal_field.dart';
import '../../shared/photos.dart' show newClientId;
import '../inventory/inventory_common.dart';
import '../tutorial/targets.dart';

/// Receipts sent without a definite answer, by [receiptScope]. They outlive the dialog, so
/// closing and reopening it cannot start a second receipt while the first may be booked, and a
/// receipt left in one environment is never sent to another that holds the same order.
final unsettledReceipts = <String, ReceiveGoodsInput>{};

/// The key of a receipt for [poId] sent to [serverUrl] for [companyId].
String receiptScope(String serverUrl, String? companyId, String poId) =>
    '$serverUrl|${companyId ?? ''}|$poId';

/// Code of a passing conflict (a deadlock): the same request can be sent again.
const retryCode = 'retry';

/// Code of a receipt id sent again with other content than the receipt was booked with.
const receiptAlreadyBookedCode = 'receipt_already_booked';

/// Whether an error answer proves the receipt was not booked. A passing conflict ([code]
/// [retryCode]) proves nothing. A first attempt rolls back on any other 4xx but a 408, which a
/// proxy can send while the server still books the receipt. Once an attempt went unanswered, the
/// server replays a booked receipt before it checks anything else, so a validation, not-found or
/// lasting conflict answer proves that one was not booked; a 401, 403, 408 or 429 never reached
/// that check.
bool receiptSettledBy(int status, {String? code, required bool retry}) {
  if (code == retryCode) return false;
  return retry
      ? const {400, 404, 409, 422}.contains(status)
      : status >= 400 && status < 500 && status != 408;
}

/// What the dialog pops once a receipt is booked: the [receipt], and whether it was booked as
/// first sent rather than with the changes made after its reply went missing.
class ReceiptBooked {
  const ReceiptBooked(this.receipt, {this.asFirstSent = false});

  final GoodsReceiptDetail receipt;
  final bool asFirstSent;
}

/// Parses a decimal typed by the user (comma or dot); null when it is not a number.
double? parseQuantity(String text) =>
    double.tryParse(text.trim().replaceAll(',', '.'));

/// Splits the serial numbers typed one per line (commas also separate); blanks are dropped.
List<String> parseSerials(String text) => [
  for (final s in text.split(RegExp(r'[\n,]')))
    if (s.trim().isNotEmpty) s.trim(),
];

String _fmt(double v) =>
    v == v.roundToDouble() ? v.toStringAsFixed(0) : v.toString();

class _ReceiveLine {
  _ReceiveLine(this.line, this.remaining, {String? qty})
    : qty = DecimalInputController(text: qty ?? _fmt(remaining));
  final PurchaseOrderLine line;
  final double remaining;
  final DecimalInputController qty;
  final lot = TextEditingController();
  final serials = TextEditingController();
  String tracking = 'none';

  void dispose() {
    qty.dispose();
    lot.dispose();
    serials.dispose();
  }
}

/// Dialog that books a goods receipt for the open lines of [po]. It posts the receipt itself, shows
/// backend errors (409/422) inline, and pops a [ReceiptBooked] on success.
class ReceiveGoodsDialog extends ConsumerStatefulWidget {
  /// Receives goods for [po].
  const ReceiveGoodsDialog({super.key, required this.po});

  /// The purchase order being received.
  final PurchaseOrderDetail po;

  @override
  ConsumerState<ReceiveGoodsDialog> createState() => _ReceiveGoodsDialogState();
}

class _ReceiveGoodsDialogState extends ConsumerState<ReceiveGoodsDialog> {
  late final List<_ReceiveLine> _rows;
  final _carrier = TextEditingController();
  final _tracking = TextEditingController();
  final _note = TextEditingController();
  final _notes = TextEditingController();
  String? _location;
  String? _error;
  bool _busy = false;

  /// One id for this receipt: sending it again after a lost reply returns the receipt that was
  /// booked instead of booking the goods twice.
  final _receiptId = newClientId();

  /// A receipt sent without a definite answer (no reply, or a server error): it may have been
  /// booked, so the form is locked and booking again resends exactly this request.
  ReceiveGoodsInput? _unsettled;

  /// The dialog reopened on a receipt still unsettled from an earlier opening.
  bool _resumed = false;

  /// Where this dialog's receipt is kept while it is unsettled.
  late final String _scope;

  @override
  void initState() {
    super.initState();
    final session = ref.read(sessionProvider);
    // The company the client writes to: the pinned one, else the one `/me` reported.
    final company = session.companyId ?? ref.read(meProvider).value?.company.id;
    _scope = receiptScope(session.serverUrl, company, widget.po.id);
    final pending = _unsettled = unsettledReceipts[_scope];
    _resumed = pending != null;
    _rows = [];
    for (final l in widget.po.lines) {
      final remaining =
          (parseQuantity(l.quantity) ?? 0) -
          (parseQuantity(l.quantityReceived) ?? 0);
      if (remaining <= 0) continue;
      // A pending receipt is shown as it was sent.
      final sent = pending?.lines.where((x) => x.poLineId == l.id).firstOrNull;
      final row = _ReceiveLine(
        l,
        remaining,
        qty: pending == null ? null : (sent?.quantity ?? '0'),
      );
      row.lot.text = sent?.lotNumber ?? '';
      row.serials.text = sent?.serialNumbers?.join('\n') ?? '';
      _rows.add(row);
    }
    if (pending != null) {
      _location = pending.locationId;
      _carrier.text = pending.carrier ?? '';
      _tracking.text = pending.trackingNumber ?? '';
      _note.text = pending.supplierDeliveryNote ?? '';
      _notes.text = pending.notes ?? '';
    }
    _loadTracking();
  }

  /// Looks up the tracking mode of each product; lines stay untracked if a lookup fails.
  Future<void> _loadTracking() async {
    final products = ref.read(apiProvider).products;
    for (final r in _rows) {
      try {
        final p = await products.getProduct(id: r.line.productId);
        if (!mounted) return;
        setState(() => r.tracking = p.tracking);
      } catch (_) {
        // The backend still enforces lot and serial numbers and reports what is missing.
      }
    }
  }

  @override
  void dispose() {
    for (final r in _rows) {
      r.dispose();
    }
    _carrier.dispose();
    _tracking.dispose();
    _note.dispose();
    _notes.dispose();
    super.dispose();
  }

  /// Builds the payload, or sets the first validation problem and returns null.
  ReceiveGoodsInput? _build(String warehouseId) {
    final l = context.l10n;
    final lines = <ReceiveGoodsLineInput>[];
    for (final r in _rows) {
      final quantity = r.qty.decimal;
      final q = double.tryParse(quantity ?? '');
      final name = r.line.productCode;
      if (q == null || q < 0 || q > r.remaining + 1e-9) {
        _error = l.purchReceiveQtyInvalid(name, _fmt(r.remaining));
        return null;
      }
      if (q == 0) continue;
      String? lot;
      List<String>? serials;
      if (r.tracking == 'lot') {
        lot = r.lot.text.trim();
        if (lot.isEmpty) {
          _error = l.purchReceiveLotNeeded(name);
          return null;
        }
      } else if (r.tracking == 'serial') {
        if (q != q.roundToDouble()) {
          _error = l.purchReceiveSerialWhole(name);
          return null;
        }
        serials = parseSerials(r.serials.text);
        if (serials.length != q.round() ||
            serials.toSet().length != serials.length) {
          _error = l.purchReceiveSerialCount(name, q.round());
          return null;
        }
      }
      lines.add(
        ReceiveGoodsLineInput(
          poLineId: r.line.id,
          quantity: quantity!,
          lotNumber: lot,
          serialNumbers: serials,
        ),
      );
    }
    if (lines.isEmpty) {
      _error = l.purchReceiveNothing;
      return null;
    }
    String? opt(TextEditingController c) =>
        c.text.trim().isEmpty ? null : c.text.trim();
    return ReceiveGoodsInput(
      id: _receiptId,
      warehouseId: warehouseId,
      locationId: _location!,
      carrier: opt(_carrier),
      trackingNumber: opt(_tracking),
      supplierDeliveryNote: opt(_note),
      notes: opt(_notes),
      lines: lines,
    );
  }

  Future<void> _submit() async {
    final l = context.l10n;
    setState(() => _error = null);
    final unsettled = _unsettled;
    if (unsettled != null) return _send(unsettled);
    String? warehouseId;
    for (final w in ref.read(warehousesProvider).value ?? const <Warehouse>[]) {
      if (w.locations.any((x) => x.id == _location)) warehouseId = w.id;
    }
    if (_location == null || warehouseId == null) {
      setState(() => _error = l.purchReceiveLocationNeeded);
      return;
    }
    final input = _build(warehouseId);
    if (input == null) {
      setState(() {});
      return;
    }
    return _send(input);
  }

  Future<void> _send(ReceiveGoodsInput input) async {
    final l = context.l10n;
    final retry = _unsettled != null;
    final scope = _scope;
    final api = ref.read(apiProvider).purchasing;
    unsettledReceipts[scope] = input;
    setState(() {
      _unsettled = input;
      _busy = true;
    });
    try {
      final gr = await api.receiveGoods(id: widget.po.id, body: input);
      // Settled only once the order screen hears of it: should the dialog be gone, the request
      // stays pending and booking again replays this receipt instead of starting another.
      if (!mounted) return;
      unsettledReceipts.remove(scope);
      Navigator.pop(context, ReceiptBooked(gr));
    } catch (e) {
      final response = e is DioException ? e.response : null;
      final status = response?.statusCode;
      final body = response?.data;
      final code = body is Map ? body['code'] as String? : null;
      final id = input.id;
      if (status == 409 && code == receiptAlreadyBookedCode && id != null) {
        // Booked as first sent, before these changes: show that receipt and say so. The request
        // stays pending (and the form locked) until it is shown: should loading it fail, booking
        // again repeats this with the same id instead of starting a second receipt.
        try {
          final gr = await api.getReceipt(id: id);
          if (!mounted) return;
          unsettledReceipts.remove(scope);
          Navigator.pop(context, ReceiptBooked(gr, asFirstSent: true));
        } catch (lookup) {
          if (mounted) {
            setState(() {
              _resumed = false;
              _error =
                  '${errorMessage(e)} ${errorMessage(lookup)} ${l.purchReceiveUnsettled}';
              _busy = false;
            });
          }
        }
        return;
      }
      // The answer proves nothing was booked: the form can be changed.
      final settled =
          status != null && receiptSettledBy(status, code: code, retry: retry);
      if (settled) unsettledReceipts.remove(scope);
      if (!mounted) return;
      setState(() {
        _resumed = false;
        if (settled) {
          _unsettled = null;
          _error = errorMessage(e);
        } else {
          _error = '${errorMessage(e)} ${l.purchReceiveUnsettled}';
        }
        _busy = false;
      });
    }
  }

  @override
  Widget build(BuildContext context) {
    final l = context.l10n;
    // With a single active location there is nothing to choose: preselect it.
    final choices = locationChoices(ref.watch(warehousesProvider).value ?? []);
    if (_location == null && choices.length == 1) _location = choices.single.$1;
    // Goods arrive at the receiving location (ADR 0154), when there is one.
    final receiving = [
      for (final w
          in ref.watch(warehousesProvider).value ?? const <Warehouse>[])
        if (w.active)
          for (final x in w.locations)
            if (x.active && x.purpose == 'receiving') x.id,
    ];
    if (_location == null && receiving.length == 1) {
      _location = receiving.single;
    }
    // No dismissal (barrier tap, Escape, back) while a send or lookup is in flight: its answer
    // must reach the order screen, or the stock it booked would go unreported.
    return PopScope(
      canPop: !_busy,
      child: AlertDialog(
        title: Text(l.purchReceiveTitle(widget.po.number)),
        content: SizedBox(
          width: 560,
          child: SingleChildScrollView(
            // While a receipt is unsettled the form is locked: booking again resends that receipt.
            child: AbsorbPointer(
              absorbing: _unsettled != null,
              child: Column(
                mainAxisSize: MainAxisSize.min,
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  if (_error != null || _resumed)
                    Padding(
                      padding: const EdgeInsets.only(bottom: 8),
                      child: Text(
                        _error ?? l.purchReceiveUnsettled,
                        key: const ValueKey('receive-error'),
                        style: TextStyle(
                          color: Theme.of(context).colorScheme.error,
                        ),
                      ),
                    ),
                  LocationField(
                    label: l.purchReceiveDestination,
                    value: _location,
                    onChanged: (v) => setState(() => _location = v),
                  ),
                  const SizedBox(height: 12),
                  for (final r in _rows) ...[
                    Text(
                      '${r.line.productCode} · ${r.line.productName}',
                      style: Theme.of(context).textTheme.titleSmall,
                    ),
                    DecimalField(
                      fieldKey: ValueKey('receive-qty-${r.line.lineNumber}'),
                      controller: r.qty,
                      decoration: InputDecoration(
                        labelText: l.purchReceiveQty,
                        helperText: l.purchReceiveRemaining(_fmt(r.remaining)),
                      ),
                    ),
                    if (r.tracking == 'lot')
                      TextField(
                        key: ValueKey('receive-lot-${r.line.lineNumber}'),
                        controller: r.lot,
                        decoration: InputDecoration(
                          labelText: l.stockLotNumber,
                        ),
                      ),
                    if (r.tracking == 'serial')
                      TextField(
                        key: ValueKey('receive-serials-${r.line.lineNumber}'),
                        controller: r.serials,
                        minLines: 2,
                        maxLines: 6,
                        decoration: InputDecoration(
                          labelText: l.serialNumbers,
                          helperText: l.purchReceiveSerialsHelp,
                        ),
                      ),
                    const SizedBox(height: 12),
                  ],
                  TextField(
                    key: const ValueKey('receive-carrier'),
                    controller: _carrier,
                    decoration: InputDecoration(labelText: l.carrier),
                  ),
                  TextField(
                    key: const ValueKey('receive-tracking'),
                    controller: _tracking,
                    decoration: InputDecoration(labelText: l.trackingNumber),
                  ),
                  TextField(
                    key: const ValueKey('receive-delivery-note'),
                    controller: _note,
                    decoration: InputDecoration(labelText: l.purchDeliveryNote),
                  ),
                  TextField(
                    key: const ValueKey('receive-notes'),
                    controller: _notes,
                    maxLines: 2,
                    decoration: InputDecoration(labelText: l.notes),
                  ),
                ],
              ),
            ),
          ),
        ),
        actions: [
          TextButton(
            key: const ValueKey('receive-cancel'),
            onPressed: _busy ? null : () => Navigator.pop(context),
            child: Text(l.cancel),
          ),
          TutorialTarget(
            id: 'po-receive-submit',
            child: FilledButton(
              key: const ValueKey('receive-submit'),
              onPressed: _busy ? null : _submit,
              child: Text(l.purchReceiveGoods),
            ),
          ),
        ],
      ),
    );
  }
}
