import * as THREE from '/three/three.module.js'

const lit = new URLSearchParams(location.search).get('lit') === '1'
const renderer = new THREE.WebGLRenderer(lit ? { antialias: true } : {})
document.body.append(renderer.domElement)
const scene = new THREE.Scene()
const camera = new THREE.PerspectiveCamera(32, 1, 0.05, 300)
camera.position.set(1, 2.35, 6.85)
camera.lookAt(0, 0.96, 0)

function add(geometry, color, roughness, metalness) {
  const mesh = new THREE.Mesh(geometry, new THREE.MeshStandardMaterial({
    color, roughness, metalness,
  }))
  scene.add(mesh)
  return mesh
}

const ground = add(new THREE.PlaneGeometry(200, 200), 0x999187, 0.72, 0)
ground.rotation.x = -Math.PI / 2
const box = add(new THREE.BoxGeometry(1.8, 1.8, 1.8), 0xe4d6bc, 0.39, 0)
box.position.set(-1.28, 0.9, 0)
box.rotation.y = -0.57
const sphere = add(new THREE.SphereGeometry(0.98, 96, 64), 0xc57847, 0.25, 0.83)
sphere.position.set(1.23, 0.98, 0)

const sun = new THREE.DirectionalLight(0xffffff, Math.PI)
sun.position.set(-2.8, 3.3, 3.6)
scene.add(sun)

if (lit) {
  scene.background = new THREE.Color(0xb8d1eb)
  scene.add(new THREE.HemisphereLight(0xe2eeff, 0xd6c0a5, 1.35))
  renderer.shadowMap.enabled = true
  renderer.shadowMap.type = THREE.PCFShadowMap
  sun.castShadow = true
  sun.shadow.mapSize.set(2048, 2048)
  sun.shadow.normalBias = 0.007
  Object.assign(sun.shadow.camera, { left: -5, right: 5, top: 5, bottom: -5, near: 0.1, far: 12 })
  sun.shadow.camera.updateProjectionMatrix()
  for (const mesh of [box, sphere, ground]) {
    mesh.castShadow = mesh !== ground
    mesh.receiveShadow = true
  }
}

function render() {
  renderer.setSize(innerWidth, innerHeight)
  camera.aspect = innerWidth / innerHeight
  camera.updateProjectionMatrix()
  renderer.render(scene, camera)
}

window.addEventListener('resize', render)
render()
document.body.dataset.ready = 'true'
