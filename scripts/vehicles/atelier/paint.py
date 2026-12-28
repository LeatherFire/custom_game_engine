"""Stock finishes. sRGB hex for the art file, linear factors in the GLBs."""
# Surface, metallic, roughness, optional clearcoat / light / transmission.
finishes={
    'chalk':      ('eeeae0',.26,.225,'clear'),
    'sideprint':  ('ffffff',.24,.239,'clear'),
    'bonnet':     ('ffffff',.24,.239,'clear'),
    'lava':       ('d44212',.27,.23,'clear'),
    'space':      ('15171b',.38,.23,'clear'),
    'carbon':     ('ffffff',.39,.323,'clear'),
    'canopy':     ('b1c3c9',0.,.069,'glass'),
    'mirror':     ('c8d0d3',.98,.086),
    'strut':      ('dc5217',.42,.31,'clear'),
    'coil':       ('ffad18',.29,.245,'clear'),
    'copper':     ('c47133',.83,.29),
    'bronze':     ('75563b',.80,.32,'clear'),
    'bronzeEdge': ('a37b54',.88,.255),
    'piston':     ('d3d7d8',.95,.156),
    'inox':       ('bcc0c1',.86,.235),
    'titanium':   ('b8ada2',.74,.35),
    'cast':       ('94918c',.73,.372),
    'gunmetal':   ('4c4d51',.74,.34),
    'pvd':        ('262931',.74,.31),
    'screen':     ('ffffff',.56,.44,'holes'),
    'socket':     ('0d0e12',.05,.67),
    'rubber':     ('29282a',.018,.774),
    'tread':      ('343436',.028,.69),
    'bead':       ('2e2d30',.025,.73),
    'sidewall':   ('ffffff',.026,.692),
    'mark':       ('4a4848',.028,.628),
    'graphite':   ('25272a',.13,.49),
    'weave':      ('25252a',0.,.85),
    'belt':       ('cd3418',0.,.61),
    'brake':      ('aa1c0b',.4,.29,'clear'),
    'red':        ('680714',.33,.17,'clear'),
    'led':        ('d4edff',.18,.165,(.84,.966,1.)),
    'tail':       ('ff2408',.21,.21,(1.,.013,.002)),
    'rev-limit':  ('ff2408',.21,.21,(1.,.013,.002)),
    'reverse':    ('565e66',.51,.19,(.875,.962,1.)),
    'lcd':        ('84efff',.045,.18,(.15,.71,.98)),
}

def rgb(s):
    def comp(v):
        c=int(v,16)/255
        return c/12.92 if c<=.04045 else ((c+.055)/1.055)**2.4
    return [comp(s[i:i+2]) for i in (0,2,4)]
