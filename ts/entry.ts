import chrome from '../game/chrome'
import { night, nightDesk, nightWindow, nightPlan, nightTour } from '../game/night'
import main from '../game/main'
import car from '../game/car'
import architecture from '../game/architecture'
import nature from '../game/nature'
import ridge from '../game/ridge'
import lake from '../game/lake'
import river from '../game/river'
import sea from '../game/sea'
import ocean from '../game/ocean'
import valley from '../game/valley'
import physics from '../game/physics'
import flight from '../game/flight'
import playground from '../game/input'
import walk from '../game/walk'
import { loft, loftDetail, listening, listeningDetail } from '../game/interiors'
import studio from '../game/studio'
import sky from '../game/sky'
import hall from '../game/hall'
import atelier, { detail } from '../game/atelier'
import { createScene, type Scene } from './engine'

const scenes = [
  main, car, architecture, nature,
  studio, (scene: Scene) => studio(scene, '#2255ea'),
  chrome, sky, (scene: Scene) => sky(scene, true), hall, atelier, detail, ridge, lake, river, sea, ocean, valley, physics, flight, playground, walk,
  loft, loftDetail, listening, listeningDetail,
  night, nightDesk, nightWindow, nightPlan, nightTour,
]

export default function start(saved: string, slot = 0) {
  const setup = scenes[slot]
  if (!setup) throw new Error('Invalid scene')
  return createScene(setup, saved)
}
