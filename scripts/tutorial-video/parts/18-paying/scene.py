PART='eighteen'; TITLE='Paying suppliers'; SUB='Chapter 18: a checked account and a payment run'; HAT='Your hat: accountant'
ENDLINE='Tutorial, part eighteen: paying suppliers'; NEXT='Next: reading the figures'
ITEMS=[
 P('o_acc','Supplier bank account','never straight from an e-mail','S.account.start+0.5','S.alone.start-0.1',center=True),
 P('o_alone','A second person','or: one person may pay alone','S.alone.start+0.5','S.check.start-0.1',center=True),
 P('o_check','Confirm','compared with another source','S.check.start+0.3','S.prepare.start-0.1',center=True),
 P('o_prep','Payment run','approved · due · one transfer per supplier','S.prepare.start+0.5','S.approve.start-0.1',center=True),
 P('o_appr','Approve','supplier · account · amount','S.approve.start+0.3','S.file.start-0.1',center=True),
 P('o_file','The file for the bank','not in a practice environment','S.file.start+0.5','S.state.start-0.1',center=True),
 P('o_state','In payment','never paid twice','S.state.start+0.3','S.close.start-0.1',center=True),
 P('o_close','Two pairs of eyes','enter · confirm · prepare · approve','S.close.start','endIn+0.4',center=True),
]
