PART='thirty'; TITLE='What do we owe the taxman?'; SUB='Chapter 30: the Belgian VAT return'; HAT='Your hat: finance'
ENDLINE='Tutorial, part thirty: what do we owe the taxman?'; NEXT='That is the whole story. Now it is your turn'
ITEMS=[
 P('o_open','VAT return (Belgium)','one month, or one quarter','S.open.start+0.5','S.month.start-0.1',center=True),
 P('o_month','Choose the month','the month of your invoices','S.month.start+0.5','S.sales.start-0.1',center=True),
 P('o_sales','Grids 45 and 49','the invoice, and the credit note','S.sales.start+0.5','S.behind.start-0.1',center=True),
 P('o_behind','Grid 59','the VAT you may deduct','S.behind.start+0.5','S.result.start-0.1',center=True),
 P('o_result','Grid 72','the taxman owes you','S.result.start+0.5','S.clients.start-0.1',center=True),
 P('o_clients','Client listing','once a year, by 31 March','S.clients.start+0.5','S.close.start-0.1',center=True),
 P('o_close','The whole story','from the first e-mail to the VAT return','S.close.start','endIn+0.4',center=True),
]
