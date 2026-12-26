PART='twenty-seven'; TITLE='A conveyor comes back'; SUB='Chapter 27: a parcel, a repair, and the way back'; HAT='Your hat: repair desk'
ENDLINE='Tutorial, part twenty-seven: a conveyor comes back'; NEXT='That is the whole story. Now it is your turn'
ITEMS=[
 P('o_announce','Announced','a repair waits for its parcel','S.announce.start+0.5','S.register.start-0.1',center=True),
 P('o_register','Receiving','a parcel from Brightwheel','S.register.start+0.5','S.open.start-0.1',center=True),
 P('o_open','Open parcel','what is in the box?','S.open.start+0.5','S.match.start-0.1',center=True),
 P('o_match','Match with a repair','parcel + repair','S.match.start+0.5','S.route.start-0.1',center=True),
 P('o_route','Route to department','the Mechanical workshop','S.route.start+0.5','S.work.start-0.1',center=True),
 P('o_work','Start work','your hat: mechanic','S.work.start+0.5','S.findings.start-0.1',center=True),
 P('o_findings','Findings','what was wrong, what you did','S.findings.start+0.5','S.ready.start-0.1',center=True),
 P('o_ready','Completed','it runs again','S.ready.start+0.5','S.ship.start-0.1',center=True),
 P('o_ship','Shipped back','on its way to Brightwheel','S.ship.start+0.5','S.close.start-0.1',center=True),
 P('o_close','The whole story','sell · build · deliver · repair','S.close.start','endIn+0.4',center=True),
]
