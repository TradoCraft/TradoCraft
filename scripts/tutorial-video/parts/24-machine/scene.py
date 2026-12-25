PART='twenty-four'; TITLE='A machine of your own'; SUB='Chapter 24: a fixed asset, and its cost per month'; HAT='Your hat: accountant'
ENDLINE='Tutorial, part twenty-four: a machine of your own'; NEXT='That is the whole story. Now it is your turn'
ITEMS=[
 P('o_category','Asset category','accounts · 60 months','S.category.start+0.5','S.invoice.start-0.1',center=True),
 P('o_invoice','Supplier invoice','without a purchase order','S.invoice.start+0.5','S.approve.start-0.1',center=True),
 P('o_approve','Approve with a reason','the reason stays with the invoice','S.approve.start+0.5','S.create.start-0.1',center=True),
 P('o_create','Create asset','from the line of the invoice','S.create.start+0.5','S.activate.start-0.1',center=True),
 P('o_activate','Activate','€12,000 ÷ 60 months = €200','S.activate.start+0.5','S.month.start-0.1',center=True),
 P('o_month','Depreciation','per month · or automatically','S.month.start+0.5','S.read.start-0.1',center=True),
 P('o_read','Profit and loss','€200 instead of €12,000','S.read.start+0.5','S.close.start-0.1',center=True),
 P('o_close','The whole story','sell · build · deliver · buy','S.close.start','endIn+0.4',center=True),
]
