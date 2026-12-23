use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum ModrinthCategory {
  Adventure,
  Cursed,
  Decoration,
  Economy,
  Equipment,
  Food,
  GameMechanics,
  Library,
  Magic,
  Management,
  Minigame,
  Mobs,
  Optimization,
  Social,
  Storage,
  Technology,
  Transportation,
  Utility,
  WorldGeneration,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum ModrinthAdvancedExclusions {
  AIGeneratedContent(Option<ModrinthAIGeneratedContent>),
  GenerativeAIFunctionality,
  Advertisements,
  PhotosensitivityTriggers,
  ExternalSystemInteractions,
  Telemetry(Option<ModrinthTelemetry>),
  PaidFeatures,
  Archived,
  Mods,
  DataPacks,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum ModrinthTelemetry {
  OptIn,
  OptOut,
  AlwaysActive,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum ModrinthAIGeneratedContent {
  AICode,
  AIAssets,
  AIText,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum ModrinthLicense {
  OpenSource,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum ModrinthModLoader {
  Fabric,
  Forge,
  NeoForge,
  Babric,
  BTA,
  // JavaAgent,
  LegacyFabric,
  // LiteLoader,
  // Risugami,
  // NilLoader,
  // Ornithe,
  Quilt,
  // Rift,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum ModrinthResourcePacksCategory {
  Combat,
  Cursed,
  Decoration,
  Modded,
  Realistic,
  Simplistic,
  Themed,
  Tweaks,
  Utility,
  VanillaLike,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum ModrinthResourcePacksFeature {
  Audio,
  Blocks,
  Core,
  Entities,
  Environment,
  Equipment,
  Fonts,
  GUI,
  Items,
  Locale,
  Models,
}

// it is (Number)x
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum ModrinthResourcePacksResolution {
  X8, // 8x or lower
  X16,
  X32,
  X48,
  X64,
  X128,
  X256,
  X512, // 512x or higher
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum ModrinthShadersCategory {
  Cartoon,
  Cursed,
  Fantasy,
  Realistic,
  SemiRealistic,
  VanillaLike,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum ModrinthShadersFeature {
  Atmosphere,
  Bloom,
  ColoredLighting,
  Foliage,
  PathTracing,
  PBR,
  Reflections,
  Shadows,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum ModrinthShadersPerformance {
  Potato,
  Low,
  Medium,
  High,
  Screenshot,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum ModrinthShadersLoader {
  Iris,
  OptiFine,
  VanillaShader,
  Canvas,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum ModrinthModpacksCategory {
  Adventure,
  Challenging,
  Combat,
  KitchenSink,
  Lightweight,
  Magic,
  Multiplayer,
  Optimization,
  Quests,
  Technology,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum ModrinthModpacksLoader {
  Fabric,
  Forge,
  NeoForge,
  Quilt,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum ModrinthPluginsLoader {
  Paper,
  Spigot,
  Bukkit,
  Folia,
  Purpur,
  // Sponge,
}

// Software Not yet supported
// #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
// pub enum PluginsPlatform {
//   BungeeCord,
//   GeyserExtension,
//   Velocity,
//   Waterfall,
// }
