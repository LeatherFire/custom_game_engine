import {loft,library,bookcase,records,volumes,canvas,drape} from './rooms.mjs'
import {sofa,lounge} from './seating.mjs'
import {rug,coffee,pedestal,books,vase,pottery,tea,olive,knot} from './objects.mjs'
import {pendant,standard,mushroom,sconce} from './fixtures.mjs'
import {receiver,deck,sideboard,speaker} from './stereo.mjs'

// An asset has one stable file, an English glTF node name and a Turkish
// name for the native browser. The origin sits on its mounting surface.
export const models={
  'garden-room':['Garden room',loft,'Bahçe salonu'],
  'listening-room':['Listening room',library,'Plak odası'],
  'linen-drape':['Linen drape',drape,'Keten perde'],
  'mineral-print':['Mineral print',canvas,'Mineral baskı'],
  'boucle-sofa':['Bouclé sofa',sofa,'Bukle kanepe'],
  'leather-chair':['Leather chair',g=>lounge(g,'port','walnut'),'Deri koltuk'],
  'moss-chair':['Moss chair',g=>lounge(g,'moss','honey'),'Yosun koltuk'],
  'woven-rug':['Woven rug',rug,'Dokuma halı'],
  'stone-table':['Travertine table',coffee,'Traverten sehpa'],
  'pedestal':['Side table',pedestal,'Yan sehpa'],
  'stack':['Stack of books',books,'Üst üste kitaplar'],
  'field-vase':['Wildflowers',vase,'Kır çiçekleri'],
  'ceramics':['Stoneware',pottery,'Seramikler'],
  'cup':['Tea cup',tea,'Çay fincanı'],
  'olive':['Olive tree',olive,'Zeytin ağacı'],
  'kilim':['Evening kilim',g=>rug(g,'kilim'),'Akşam kilimi'],
  'nocturne':['Nocturne',g=>canvas(g,'nocturne'),'Gece baskısı'],
  'paper-pendant':['Paper pendant',pendant,'Kâğıt sarkıt'],
  'brass-knot':['Brass knot',knot,'Pirinç düğüm'],
  'floor-lamp':['Reading lamp',g=>standard(g,true),'Okuma lambası'],
  'mushroom':['Table lamp',mushroom,'Masa lambası'],
  'sconce':['Globe sconce',sconce,'Küre aplik'],
  'bookcase':['Walnut bookcase',bookcase,'Ceviz kitaplık'],
  'volumes':['Books',volumes,'Kitaplar'],
  'records':['Vinyl collection',records,'Plak koleksiyonu'],
  'sideboard':['Stereo cabinet',sideboard,'Müzik dolabı'],
  'deck':['Turntable',deck,'Pikap'],
  'receiver':['Amplifier',receiver,'Amfi'],
  'speaker':['Speaker',speaker,'Hoparlör'],
}
