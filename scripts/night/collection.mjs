// Rigid CC0 pieces share one lightmap. Original, non-overlapping
// texture charts stay intact. The notebook has overlapping UVs, so it
// remains lit by the real-time renderer. Coordinates below are in texels.
export const propAtlas={size:1536,gutter:4}
export const props={
  chair:{id:'mid_century_lounge_chair',nodes:[0],rect:[0,0,1024],kind:'seat',size:1024},
  cushion:{id:'throw_pillows_01',nodes:[0,1],rect:[0,1024,512],kind:'cover',size:768},
  radio:{id:'vintage_radio_transceiver',nodes:[0,1],rect:[1024,0,512],kind:'tuner',size:1024},
  boots:{id:'rubber_boots',nodes:[2,3],material:1,offset:[-.3,0,0],kind:'shoes',size:768},
  logbook:{id:'binder_notebook',nodes:[0],kind:'book',size:768}
}
