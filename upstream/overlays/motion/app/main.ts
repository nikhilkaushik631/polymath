import * as THREE from 'three';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';
import { SplatMesh } from 'iris-motion';
import './style.css';

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;
const status = $('status');
const fileInput = $<HTMLInputElement>('file');
const viewport = document.querySelector<HTMLElement>('.viewport')!;
const host = $('canvas');
const root = document.documentElement;
let dark = !matchMedia('(prefers-color-scheme: light)').matches;
try { dark = localStorage.getItem('iris-motion-theme') ? localStorage.getItem('iris-motion-theme') === 'dark' : dark; } catch { /* Storage is optional. */ }
let scene: THREE.Scene;
let renderer: THREE.WebGLRenderer;
let camera: THREE.PerspectiveCamera;
let controls: OrbitControls;
let content: THREE.Object3D | undefined;
let fileMesh: SplatMesh | undefined;
let playing = !matchMedia('(prefers-reduced-motion: reduce)').matches;
let speed = 1;
let loadId = 0;
const clock = new THREE.Clock();

function applyTheme() {
  root.dataset.theme = dark ? 'dark' : 'light';
  $('theme').textContent = dark ? 'Light mode' : 'Dark mode';
  $('theme').setAttribute('aria-label', dark ? 'Switch to light theme' : 'Switch to dark theme');
  if (scene) scene.background = new THREE.Color(dark ? 0x111111 : 0xeaeaea);
  if (content?.userData.demo) {
    content.traverse(object => {
      if (object instanceof THREE.Mesh) (object.material as THREE.MeshStandardMaterial).color.set(dark ? 0xd9d9d9 : 0x303030);
    });
  }
}
function playLabel() {
  $('play').textContent = playing ? 'Pause animation' : 'Play animation';
  $('play').setAttribute('aria-pressed', String(playing));
}
function clearScene() {
  if (content) {
    scene.remove(content);
    if (fileMesh) fileMesh.dispose();
    else content.traverse(object => {
      if (object instanceof THREE.Mesh) {
        object.geometry.dispose();
        const materials = Array.isArray(object.material) ? object.material : [object.material];
        for (const material of materials) material.dispose();
      }
    });
  }
  fileMesh = undefined;
  content = undefined;
}
function fitCamera() {
  if (!content) return;
  const box = fileMesh ? fileMesh.getBoundingBox(false) : new THREE.Box3().setFromObject(content);
  if (box.isEmpty()) return;
  const center = box.getCenter(new THREE.Vector3());
  const span = Math.max(...box.getSize(new THREE.Vector3()).toArray(), 0.1);
  const distance = span / (2 * Math.tan(THREE.MathUtils.degToRad(camera.fov / 2))) / Math.min(camera.aspect, 1) * 1.5;
  controls.target.copy(center);
  camera.position.copy(center).add(new THREE.Vector3(0.45, 0.3, 1).normalize().multiplyScalar(distance));
  camera.near = Math.max(distance / 1000, 0.001);
  camera.far = Math.max(distance * 100, 1000);
  camera.updateProjectionMatrix();
  controls.update();
}
function demo() {
  loadId++;
  clearScene();
  const group = new THREE.Group();
  group.userData.demo = true;
  const geometry = new THREE.TorusGeometry(1.7, 0.026, 12, 160);
  for (let i = 0; i < 9; i++) {
    const material = new THREE.MeshStandardMaterial({ color: dark ? 0xd9d9d9 : 0x303030, metalness: 0.55, roughness: 0.3 });
    const ring = new THREE.Mesh(geometry.clone(), material);
    ring.rotation.set(i * Math.PI / 9, i * Math.PI / 13, 0);
    group.add(ring);
  }
  geometry.dispose();
  const sphere = new THREE.Mesh(new THREE.SphereGeometry(0.35, 32, 24), new THREE.MeshStandardMaterial({ color: dark ? 0xd9d9d9 : 0x303030, metalness: 0.7, roughness: 0.2 }));
  group.add(sphere);
  content = group;
  scene.add(group);
  $('scene-name').textContent = 'Orbit study';
  $('scene-detail').textContent = 'An original procedural scene';
  $('render-state').textContent = 'Ready · Nothing is uploaded';
  status.textContent = '';
  fitCamera();
}
async function openFile(file: File) {
  const suffix = file.name.split('.').pop()?.toLowerCase();
  if (!['ply', 'splat', 'ksplat', 'spz'].includes(suffix ?? '')) { status.textContent = 'Choose a PLY, SPLAT, KSPLAT, or SPZ file.'; return; }
  if (file.size > 512 * 1024 * 1024) { status.textContent = 'Choose a scene smaller than 512 MB.'; return; }
  const id = ++loadId;
  status.textContent = `Opening ${file.name}…`;
  let mesh: SplatMesh | undefined;
  try {
    mesh = new SplatMesh({ fileBytes: await file.arrayBuffer(), fileName: file.name });
    await mesh.initialized;
    if (id !== loadId) { mesh.dispose(); return; }
    clearScene();
    fileMesh = mesh;
    content = mesh;
    scene.add(mesh);
    $('scene-name').textContent = file.name;
    $('scene-detail').textContent = `${(file.size / (1024 * 1024)).toFixed(1)} MB · Opened from your computer`;
    $('render-state').textContent = 'Scene ready · Local file';
    status.textContent = '';
    fitCamera();
  } catch (error) {
    mesh?.dispose();
    if (id === loadId) status.textContent = `Could not open this scene. ${error instanceof Error ? error.message : 'The file may be damaged or unsupported.'}`;
  }
}
applyTheme();
playLabel();
$('theme').onclick = () => { dark = !dark; applyTheme(); try { localStorage.setItem('iris-motion-theme', dark ? 'dark' : 'light'); } catch { /* Optional. */ } };
$('credits-button').onclick = () => $<HTMLDialogElement>('credits').showModal();
$('close-credits').onclick = () => $<HTMLDialogElement>('credits').close();
try {
  scene = new THREE.Scene();
  renderer = new THREE.WebGLRenderer({ antialias: true, preserveDrawingBuffer: true });
  renderer.setPixelRatio(Math.min(devicePixelRatio, 2));
  host.appendChild(renderer.domElement);
  camera = new THREE.PerspectiveCamera(45, 1, 0.01, 1000);
  controls = new OrbitControls(camera, renderer.domElement);
  controls.enableDamping = true;
  scene.add(new THREE.HemisphereLight(0xffffff, 0x555555, 3));
  const light = new THREE.DirectionalLight(0xffffff, 4);
  light.position.set(3, 5, 4);
  scene.add(light);
  new ResizeObserver(() => {
    const { width, height } = host.getBoundingClientRect();
    renderer.setSize(width, height);
    camera.aspect = width / Math.max(height, 1);
    camera.updateProjectionMatrix();
  }).observe(host);
  camera.aspect = host.clientWidth / Math.max(host.clientHeight, 1);
  applyTheme();
  demo();
  $('open').onclick = () => fileInput.click();
  fileInput.onchange = () => { const file = fileInput.files?.[0]; if (file) void openFile(file); fileInput.value = ''; };
  $('play').onclick = () => { playing = !playing; playLabel(); };
  $<HTMLInputElement>('speed').oninput = event => { speed = Number((event.target as HTMLInputElement).value); $('speed-value').textContent = `${speed.toFixed(1)}×`; };
  $('reset').onclick = fitCamera;
  $('demo').onclick = demo;
  $('snapshot').onclick = () => {
    renderer.render(scene, camera);
    renderer.domElement.toBlob(blob => {
      if (!blob) { status.textContent = 'The image could not be saved.'; return; }
      const url = URL.createObjectURL(blob);
      const link = document.createElement('a');
      link.href = url; link.download = 'iris-motion.png'; link.click();
      setTimeout(() => URL.revokeObjectURL(url), 1000);
    });
  };
  viewport.addEventListener('dragover', event => { event.preventDefault(); $('drop-hint').hidden = false; });
  viewport.addEventListener('dragleave', event => { if (!viewport.contains(event.relatedTarget as Node)) $('drop-hint').hidden = true; });
  viewport.addEventListener('drop', event => { event.preventDefault(); $('drop-hint').hidden = true; const file = event.dataTransfer?.files[0]; if (file) void openFile(file); });
  viewport.addEventListener('keydown', event => { if (event.code === 'Space' && event.target === viewport) { event.preventDefault(); playing = !playing; playLabel(); } });
  renderer.setAnimationLoop(() => {
    const dt = Math.min(clock.getDelta(), 0.05);
    if (playing && content) content.rotation.y += dt * speed * 0.2;
    controls.update();
    renderer.render(scene, camera);
  });
} catch (error) {
  status.textContent = 'This browser could not start WebGL2. Open Iris Motion in a browser with hardware acceleration enabled.';
  $('render-state').textContent = '3D rendering unavailable';
  for (const id of ['open', 'play', 'reset', 'snapshot', 'demo', 'speed']) ($<HTMLButtonElement>(id)).disabled = true;
  console.error(error);
}
