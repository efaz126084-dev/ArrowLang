# Spark3D ? Open-Source 3D, Voxel & Realistic Physics Engine for Lightning

**Spark3D** is an open-source, zero-GC game engine built natively in **Lightning** (`v1.0.0`). Anyone can use Spark3D to build 3D physics games, voxel worlds, and realistic PBR simulations without garbage-collection lag.

### Features
* **Zero-GC Frame Arena (`region`):** Deterministic $O(1)$ per-frame memory cleanup.
* **3D Rigid-Body Physics:** Gravity integration, velocity damping, and 3D AABB collision detection.
* **Voxel World & Raycasting:** Fast $16 \times 16 \times 16$ chunk indexing and ray-hit queries.
* **Realistic Lighting Math:** Pure, deterministic Lambertian + Blinn-Phong lighting shaders.

### Run the 3D + Voxel + Realistic Lighting Demo
```bash
lightning run packages/spark3d/spark3d_demo.lt
```

### 3D Perspective Voxel Raycaster
```bash
lightning run packages/spark3d/spark3d_renderer.lt
```

### Real-Time Ternary Enemy AI & Particle Simulation
```bash
lightning run packages/spark3d/spark3d_live_game.lt
```
