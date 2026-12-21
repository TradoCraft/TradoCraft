import 'package:material_ui/material_ui.dart';

import '../../app/api.dart';
import '../../l10n/l10n.dart';

/// Picks an account by typing its code or a part of its name; the arrow keys move through the
/// matches and Enter takes the highlighted one.
class AccountField extends StatefulWidget {
  const AccountField({
    super.key,
    required this.accounts,
    required this.initial,
    required this.focusNode,
    this.enabled = true,
    this.label,
    required this.onSelected,
  });

  final List<Account> accounts;
  final Account? initial;
  final FocusNode focusNode;
  final bool enabled;

  /// Shown above the field, for a form; a line of an entry has none.
  final String? label;

  /// Called with the picked account, and with null once the text no longer shows it.
  final ValueChanged<Account?> onSelected;

  static String display(Account a) => '${a.code}  ${a.name}';

  @override
  State<AccountField> createState() => _AccountFieldState();
}

class _AccountFieldState extends State<AccountField> {
  late final _controller = TextEditingController(
    text: widget.initial == null ? '' : AccountField.display(widget.initial!),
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
        _controller.text != AccountField.display(selected)) {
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
    displayStringForOption: AccountField.display,
    optionsBuilder: _matches,
    onSelected: _select,
    fieldViewBuilder: (context, controller, focusNode, onFieldSubmitted) =>
        TextField(
          controller: controller,
          focusNode: focusNode,
          enabled: widget.enabled,
          decoration: InputDecoration(
            isDense: true,
            labelText: widget.label,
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
                title: Text(AccountField.display(list[i])),
                onTap: () => onSelected(list[i]),
              ),
            ),
          ),
        ),
      );
    },
  );
}
