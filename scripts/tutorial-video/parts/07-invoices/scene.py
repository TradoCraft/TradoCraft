PART='seven'; TITLE='Checking the invoices'; SUB='Chapter 7: supplier invoices and the three-way match'; HAT='Your hat: accountant'
ENDLINE='Tutorial, part seven: checking the invoices'; NEXT='Next: building the conveyors'
EXTRA_CSS='.three { display:flex; gap:.8vw; align-items:center; font-size:2.8vh; font-weight:700; } .three b { padding:1vh 1vw; border-radius:1.2vh; border:.25vh solid var(--amber); } .three i { font-style:normal; color:var(--mute); }'
three=('<div class="card" style="top:62vh;left:33vw;right:auto;width:34vw"><h3>The three-way match</h3><div class="three"><b id="t1">Ordered</b><i>=</i><b id="t2">Received</b><i>=</i><b id="t3">Invoiced</b></div>'
       '<div id="t4" style="margin-top:1.6vh;font-size:2.5vh;color:#7bd88f;font-weight:700">Green: they agree within the tolerances</div></div>')
two=('<div class="card" style="top:82vh;left:29vw;right:auto;width:42vw"><h3>TUT-INV-002 · no purchase order</h3>'
     '<div class="row"><code>Motors × 10</code><span>invoiced at <b style="color:var(--amber)" id="x1">150</b> · agreed price <b style="color:#7bd88f" id="x2">120</b></span></div></div>')
ITEMS=[
 P('o_order','Back to the purchase order','a shortcut to register the invoice','S.order.start+0.5','S.create.start-0.1',center=True),
 P('o_create','Create supplier invoice','lines from the order and receipts','S.create.start+0.3','S.match.start-0.1',center=True),
 {'id':'o_three','html':three,'show':'S.match.start+0.3','hide':'S.approve.start-0.1'},
 P('o_approve','Approve','ready for payment','S.approve.start+0.3','S.second.start-0.1',center=True),
 P('o_second','New supplier invoice','no purchase order','S.second.start+0.3','S.lines.start-0.1',center=True),
 {'id':'o_two','html':two,'show':'S.lines.start+0.2','hide':'S.mismatch.start-0.1'},
 P('o_mismatch','Orange','nothing to match against','M.orange.start+0.2','S.dispute.start-0.1',center=True),
 P('o_dispute','Dispute','cannot be paid until reopened','S.dispute.start+0.3','S.tolerances.start-0.1',center=True),
 P('o_tol','Finance › Settings','quantity and price tolerances, in percent','S.tolerances.start+0.5','S.paid.start-0.1',center=True),
 P('o_paid','Payment status','comes from Accounting','S.paid.start+0.5','S.close.start-0.1',center=True),
 P('o_close','Before money moves','order · receipt · invoice','S.close.start','endIn+0.4',center=True),
]
LIT=[('t1','M.ordered.start'),('t2','M.received.start'),('t3','M.invoiced.start'),('t4','M.green.start'),('x1','M.p150.start'),('x2','M.p120.start')]
