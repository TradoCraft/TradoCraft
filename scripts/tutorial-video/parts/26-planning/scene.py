PART='twenty-six'; TITLE='What do we need?'; SUB='Chapter 26: what to build, what to buy, what must come sooner'; HAT='Your hat: planner'
ENDLINE='Tutorial, part twenty-six: what do we need?'; NEXT='That is the whole story. Now it is your turn'
ITEMS=[
 P('o_order','A big order','32 conveyors for Brightwheel','S.order.start+0.5','S.open.start-0.1',center=True),
 P('o_open','Planning proposals','the checklist in Production','S.open.start+0.5','S.run.start-0.1',center=True),
 P('o_run','Run planning','orders · stock · on its way','S.run.start+0.5','S.read.start-0.1',center=True),
 P('o_read','Three proposals','build 24 · buy 13 · move 15','S.read.start+0.5','S.build.start-0.1',center=True),
 P('o_build','Build','24 conveyors','S.build.start+0.5','S.buy.start-0.1',center=True),
 P('o_buy','Buy','13 motors from Voltaic','S.buy.start+0.5','S.approve.start-0.1',center=True),
 P('o_approve','Approve','a draft does not count yet','S.approve.start+0.5','S.sooner.start-0.1',center=True),
 P('o_sooner','Reschedule','15 drives, sooner','S.sooner.start+0.5','S.again.start-0.1',center=True),
 P('o_again','Run planning again','nothing left to do','S.again.start+0.5','S.close.start-0.1',center=True),
 P('o_close','The whole story','sell · build · deliver · plan','S.close.start','endIn+0.4',center=True),
]
