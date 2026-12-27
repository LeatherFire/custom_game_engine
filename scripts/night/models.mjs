import {shell,bulkhead,pane,strips,hatch,badge} from './structure.mjs'
import {district,rain,trickle,cab} from './weather.mjs'

import {caseBox,bed,towel,counterWheel,capsule,grille,rotor,spin} from './berth.mjs'
import {terminal,dispatchBoard,monitors,scan,forms,bench,operator} from './dispatch.mjs'
import {sentinel,pedestal} from './sentinel.mjs'
import {sofa,plant,locker,wallChart} from './lounge.mjs'
import {table,manuals,coffee,bottle,shots,handset,transitPass} from './belongings.mjs'
export const models={
  table:['Low table',table],
  manuals:['Field manuals',manuals],
  cup:['Coffee mug',coffee],
  bottle:['Travel flask',bottle],
  remote:['Survey controller',handset],
  digit:['Clock drum',counterWheel],
  pass:['Transit pass',transitPass],
  sofa:['Watch room sofa',sofa],
  locker:['Crew lockers',locker],
  plant:['Canopy',plant],
  chart:['Lower city chart',wallChart],
  sentinel:['Midnight guard',sentinel],
  pedestal:['Gallery plinth',pedestal],
  console:['Relay console',terminal],
  dock:['Field kit and charging bench',bench],
  board:['Dispatch notices',dispatchBoard],
  online:['Outbound',monitors],
  hold:['Hold',g=>monitors(g,true)],
  cursor:['Sweep',scan],
  forms:['Clearance forms',forms],
  operator:['Operator chair',operator],
  case:['Field case',caseBox],
  towel:['Deck towel',towel],
  shots:['Tea tin',shots],
  bed:['Unmade berth',bed],
  capsule:['Upper pod',capsule],
  grille:['Extractor guard',grille],
  rotor:['Turbine',rotor,spin],
  shell:['Unit 16 / interior',shell],
  bulkhead:['Pressure frame',bulkhead],
  pane:['Wet window',pane],
  strips:['Pendant tubes',strips],
  unlit:['Pendant tubes / off',g=>strips(g,false)],
  hatch:['Service lift',hatch],
  locked:['Reader / locked',g=>badge(g,false)],
  ready:['Reader / access',g=>badge(g,true)],
  district:['The lower city',district],
  rain:['Downpour',rain],
  trickle:['Rivulets',trickle],
  cab:['Transit pod',cab],
}
