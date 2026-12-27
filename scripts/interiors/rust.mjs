// Keep the authored transforms in one place. The Rust project receives
// ordinary editable Rust source. No TS files or build script are needed by it.
import {loft,listening,views} from '../../game/interiors.ts'

function f(n) {
  if(!Number.isFinite(n))throw Error('Invalid room coordinate')
  return Number.isInteger(n)?n+'.0':String(n)
}
const vector=v=>'['+v.map(f).join(', ')+']'

function layout(name,build) {
  const lines=['pub(super) fn '+name+'(scene: &mut Island, s: &mut Commands) {']
  function lamp(kind,{position,color,range,intensity,direction,target,angle,penumbra,shadow}) {
    const rgb=color.slice(1).match(/../g).map(x=>Number.parseInt(x,16))
    lines.push('    scene.lamp(s, Light::'+kind+'()',
      '        .at('+vector(position)+')')
    if(kind==='spot')lines.push('        '+(target?'.aim_at('+vector(target):'.direction('+vector(direction))+')',
      '        .angle_deg('+f(angle)+').penumbra('+f(penumbra)+')')
    lines.push('        .color(['+rgb.join(', ')+']).range('+f(range)+').intensity('+f(intensity)+')',
      '        .shadow('+!!shadow+'));')
  }
  build({
    camera(){}, // The two camera choices are independent of the furniture.
    sun({direction,intensity}) { lines.push('    scene.sun = ('+vector(direction)+', '+f(intensity)+');') },
    model(path,{position,yaw,size}) {
      lines.push('    scene.place(s, '+JSON.stringify(path)+',',
        '        '+vector(position)+', '+f(yaw)+', '+f(size)+');')
    },
    pointLight(light){lamp('point',light)},
    spotLight(light){lamp('spot',light)},
  })
  return lines.join('\n')+'\n}\n'
}

export function rustRooms(){
  const header=[
    '//! İki Oda · konumlar metre, model dönüşleri radyan, görüş ve spot açıları derece.',
    'use super::Island;',
    'use luma_engine::game::{Commands, Light};',
    '',
    'pub(super) fn camera(s: &mut Commands, night: bool, close: bool) {',
    '    match (night, close) {',
  ]
  for(const [n,c,v] of [[false,false,views.loft],[false,true,views.loftDetail],
    [true,false,views.listening],[true,true,views.listeningDetail]]) {
    header.push('        ('+n+', '+c+') => s.camera('+vector(v.position)+', '+vector(v.target)+', '+f(v.fov)+'),')
  }
  return header.join('\n')+'\n    }\n}\n\n'+layout('garden',loft)+'\n'+layout('listening',listening)
}
