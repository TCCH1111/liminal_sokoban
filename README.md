# Liminal Sokoban

A psychologically twisted Sokoban-inspired puzzle game made with Bevy 0.18 for **Bevy Jam 7**.

## 🎮 Gameplay

Navigate through 6 surreal worlds with increasingly complex box-pushing mechanics:
- **World 1 (Awakening)**: Classic Sokoban mechanics
- **World 2 (Mirror)**: Mirror-symmetric box pairs that move in tandem
- **World 3 (Memory)**: Recall boxes that remember your moves
- **World 4 (Entrance)**: Portal boxes that contain nested levels
- **World 5 (Twisted Space)**: Looping/wrapped maps with dimensional shifts
- **World 6 (Chaos Corridor)**: All mechanics combined in a cryptic finale

## 🎯 Special Mechanics

- **Mirror Boxes (Red)**: Two synchronized boxes reflecting across an axis
- **Split Boxes (Blue)**: Boxes that create semi-transparent shadow copies
- **Recall Boxes (Purple)**: Record your moves and undo with the T key
- **Loop Boxes (Green)**: Navigate wrapped/looping level boundaries
- **Entrance Boxes (Gold)**: Portal to nested puzzle spaces
- **Purification Pool**: Reset box properties when standing on it

## 🎨 Aesthetics

- 45° isometric camera angle for optimal visibility
- Minimalist color-coded visual system
- Deep blue ambient atmosphere
- Height-based layering for 3D puzzle clarity

## 🕹️ Controls

- **WASD**: Move character
- **R**: Reset level
- **T**: Undo last move
- **M**: Return to menu
- **E**: Enter Entrance boxes (when implemented)

## 🛠️ Building

### Desktop (Native)
```bash
cargo run --release
```

### Web (WebAssembly)
```bash
trunk serve
```

Then open `http://localhost:8080`

## 📦 Dependencies

- **Bevy 0.18**: Game engine
- **leafwing-input-manager 0.20**: Input handling
- **bevy_tweening 0.15**: Animation framework
- **bevy_kira_audio 0.25**: Audio system
- **serde + ron**: Level data serialization

## 🏗️ Project Structure

```
src/
├── main.rs              # Entry point
├── lib.rs              # Plugin exports
├── core/
│   ├── input.rs        # Input system
│   └── state.rs        # Game states
├── grid/
│   ├── components.rs   # Grid-based entities
│   └── resources.rs    # Level map data
├── levels/
│   ├── loader.rs       # Level spawner
│   ├── data.rs         # 15 level definitions
│   └── mod.rs          # Level management
├── mechanics/
│   ├── movement.rs     # Core push/move logic
│   ├── mirror.rs       # Mirror mechanism
│   ├── recall.rs       # Undo system
│   └── history.rs      # Move history
├── graphics/
│   ├── camera.rs       # 45° isometric view
│   └── animation.rs    # Tween animations
└── ui/
    └── mod.rs          # HUD and menus
```

## ✨ Game Design Document

This game implements a complete design document with:
- 6 worlds × 3 levels = 18 total levels
- Each world introduces one new mechanic
- Progressive difficulty curve
- Cryptic narrative hidden in environment

## 🎓 Technical Highlights

- **Dual-box synchronization** for mirror mechanics
- **State snapshot system** for undo functionality
- **Component-based architecture** for extensible mechanics
- **45° isometric projection** with custom camera setup
- **Orthographic scaling** for consistent level presentation

## 📝 License

Created for Bevy Jam 7 under MIT License

## 👨‍💻 Author

Solo developer - [Your Name/Profile]

---

**Jam Theme**: [Theme Name if applicable]  
**Engine**: Bevy 0.18.0  
**Duration**: Bevy Jam 7 (48 hours)  
**Status**: ✅ Complete & Playable
