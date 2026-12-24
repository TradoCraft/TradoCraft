PART='nine'; TITLE='Prices and zones'; SUB='Chapter 9: price zones and prices'; HAT='Your hat: sales manager'
ENDLINE='Tutorial, part nine: price zones and prices'; NEXT='Next: a new customer writes in'
two=('<div class="card" style="top:64vh;left:34vw;right:auto"><h3>CONV-BELT-1M · one conveyor</h3>'
     '<div class="row" id="z1"><code>TUT-EXPORT · Export zone</code>€ 1.450,00</div>'
     '<div class="row" id="z2"><code>Z1 · Europe</code>€ 1.200,00</div></div>')
ITEMS=[
 P('o_admin','Administration','a price depends on the customer’s zone','S.admin.start+0.5','S.zones.start-0.1',center=True),
 P('o_zones','Price zones','three are already there','S.zones.start+0.3','S.zone.start-0.1',center=True),
 P('o_zone','New price zone','TUT-EXPORT · Export zone','S.zone.start+0.3','S.cart.start-0.1',center=True),
 P('o_cart','CONV-BELT-1M › Prices','one price per zone','S.cart.start+0.5','S.export.start-0.1',center=True),
 P('o_export','TUT-EXPORT','1450, without VAT','M.p1450.start-0.2','S.date.start-0.1',center=True),
 P('o_date','Valid from today','a later date schedules a price change','S.date.start+0.3','S.home.start-0.1',center=True),
 P('o_home','Z1','1200, without VAT','M.p1200.start-0.2','S.both.start-0.1',center=True),
 {'id':'o_two','html':two,'show':'S.both.start+0.2','hide':'S.close.start-0.1'},
 P('o_close','A price zone','customers who pay the same prices','S.close.start','endIn+0.4',center=True),
]
LIT=[('z1','S.both.start+0.3'),('z2','S.both.start+0.9')]
