PART='sixteen'; TITLE='Starting the books'; SUB='Chapter 16: accounts, automatic posting and entries'; HAT='Your hat: accountant'
ENDLINE='Tutorial, part sixteen: starting the books'; NEXT='Next: getting paid'
ITEMS=[
 P('o_setup','Set up accounting','accounts · journals · VAT · fiscal year','S.setup.start+0.5','S.automatic.start-0.1',center=True),
 P('o_auto','Automatic posting','documents make their own entries','S.automatic.start+0.3','S.earlier.start-0.1',center=True),
 P('o_early','Post earlier documents','first a preview · then for real','S.earlier.start+0.5','S.entries.start-0.1',center=True),
 P('o_ent','Entries','receipts · purchase · delivery · sale','S.entries.start+0.5','S.read.start-0.1',center=True),
 P('o_read','Debit = credit','owed by Brightwheel · earned by a sale','S.read.start+0.5','S.close.start-0.1',center=True),
 P('o_close','The books','set up once · then automatic','S.close.start','endIn+0.4',center=True),
]
