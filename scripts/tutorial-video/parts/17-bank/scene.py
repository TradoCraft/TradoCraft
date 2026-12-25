PART='seventeen'; TITLE='Getting paid'; SUB='Chapter 17: the bank statement and the payment'; HAT='Your hat: accountant'
ENDLINE='Tutorial, part seventeen: getting paid'; NEXT='You have followed one order, from e-mail to bank'
ITEMS=[
 P('o_acc','Bank accounts','IBAN · journal','S.account.start+0.5','S.statement.start-0.1',center=True),
 P('o_st','Bank statement','CODA or CAMT.053','S.statement.start+0.3','S.open.start-0.1',center=True),
 P('o_open','Certain','reference and amount both match','S.open.start+0.5','S.confirm.start-0.1',center=True),
 P('o_conf','Confirm','a person decides','S.confirm.start+0.3','S.paid.start-0.1',center=True),
 P('o_paid','Paid','it follows from the payment','S.paid.start+0.5','S.close.start-0.1',center=True),
 P('o_close','One order','e-mail · quotation · order · delivery · invoice · payment','S.close.start','endIn+0.4',center=True),
]
