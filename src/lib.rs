//! Clanker Wizards: a top-down co-op wave holdout for one to four wizards.
//!
//! The world is one section of a map, the farm, held against waves of zombies
//! with a breather between them. Each seat is a wizard that WASD walks and the
//! mouse aims, with three spells on the left button, the right button and
//! Space, an ultimate on Q and in the second act a fourth spell on E; or with
//! a gamepad, which walks on its left stick, aims with its right and casts
//! with its triggers, shoulders and A (`controls.rs`). `docs/design.md` is the game; `docs/plan.md` the milestones and
//! where they stand.
//!
//! The systems, each a module with its types, its step and its draw:
//! `wizards` the seats and their wizards, `spells` what is cast, `zombies` the
//! undead, `waves` the run's waves and breathers, `view` the frame and the
//! HUD, `codex` the pages a player reads of all of them, and `scenarios` the
//! starts that tests and `sim` begin from.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

pub mod achievements;
pub mod butcher;
pub mod chapters;
pub mod codex;
pub mod controls;
pub mod fields;
pub mod heights;
pub mod fx;
pub mod icons;
pub mod jailer;
pub mod king;
pub mod lich;
pub mod menu;
pub mod objectives;
pub mod picks;
pub mod regent;
pub mod rider;
pub mod saving;
pub mod scenarios;
pub mod undead;
pub mod spells;
pub mod view;
pub mod waves;
pub mod witch;
pub mod wizards;
pub mod zombies;

pub use chapters::ChaptersTuning;
pub use codex::{Codex, Page};
pub use picks::{Boon, Card, Choice, Mastery, MasteriesTuning, PicksTuning, Upgrade, UpgradesTuning};
pub use spells::{Blast, Bolt, Glow, Orb, Patch, SLOTS, Shape, Slot, Spell};
pub use waves::{Phase, Waves};
pub use wizards::{Seat, Wizard};
pub use zombies::{Kind, KindTuning, Zombie};

/// The seats of a match. Played alone, the seats past the first hold nothing
/// and never come into play (`wizards::arrive_and_leave`).
pub const SEATS: usize = 4;

/// The map of chapter 1.
pub const FARM: &str = "farm";

/// The numbers a person tunes while watching.
///
/// `tuning.toml` is the only place the values live. It is embedded here as the
/// default, `play` watches it on disk, and `sim` replaces or overrides it per run.
fn never_chapter() -> u32 {
    u32::MAX
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tuning {
    /// Where the game starts: `farm`, or a scenario of `scenarios.rs`.
    pub start: String,
    pub bg_color: Color,
    /// The dark of dusk: what no light reaches.
    pub ambient: Color,
    /// The light over the ambient past which overlapping lights stop adding in
    /// full: one full light, as the engine's `lights_max` holds it for Logger.
    pub light_max: Color,
    /// How much more past `light_max` overlapping lights may reach: the engine's
    /// `lights_soft` eases them into it, half of it a whole light past the most,
    /// never all of it.
    pub light_room: Color,
    pub wizard: WizardTuning,
    pub spells: SpellsTuning,
    pub zombie: ZombieTuning,
    pub waves: WavesTuning,
    pub picks: PicksTuning,
    pub upgrades: UpgradesTuning,
    /// What a mastery of an ultimate does. None in a tuning from before them.
    #[serde(default)]
    pub masteries: MasteriesTuning,
    pub chapters: ChaptersTuning,
    /// The farm's wheat that fire lights. None in a tuning from before it:
    /// fields never burn.
    #[serde(default)]
    pub fields: fields::FieldsTuning,
    /// Chapter III's objectives (2026-12-21): the waves with a task. None
    /// in a tuning from before them.
    #[serde(default)]
    pub objectives: objectives::ObjectivesTuning,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WizardTuning {
    /// Pixels a second along an axis, and on each axis of a diagonal.
    pub speed: f32,
    pub diagonal: f32,
    pub hearts: u32,
    /// Steps after a bite when a wizard cannot be bitten again.
    pub guard: u32,
    /// Steps a teammate stands beside one who is down to stand them up, and
    /// how near, in pixels.
    pub revive_steps: u32,
    pub revive_reach: f32,
    /// The most a hurt wizard's player's view shakes, in pixels (0: never),
    /// and the steps it shakes for; twice as long when it goes down.
    pub shake: f32,
    pub shake_steps: u32,
    /// Times a chapter a wizard alone in play who goes down stands up by
    /// themselves, after `revive_steps` on the ground, as a friend would have
    /// stood them up (design.md's open question; 0, never, as built).
    #[serde(default)]
    pub lone_stands: u32,
    /// What near a lone wizard who stands up is thrown back, as a nova
    /// throws but with no hurt: how far round them, and how hard (0: none).
    #[serde(default)]
    pub lone_reach: f32,
    #[serde(default)]
    pub lone_push: f32,
    /// Hearts more for every wizard from chapter `later_from` on (from the
    /// crypt; 0 hearts, none).
    #[serde(default)]
    pub later_hearts: u32,
    #[serde(default = "never_chapter")]
    pub later_from: u32,
    /// The dash, on Shift. A tuning from before it, as a kept replay holds,
    /// has none: all naught, no dash.
    #[serde(default)]
    pub dash: wizards::DashTuning,
    /// How a gamepad's right stick aims. A tuning of before has none.
    #[serde(default)]
    pub stick: controls::StickTuning,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpellsTuning {
    /// The share less each of what is cast at once hurts a rank of Twin. None
    /// in a tuning from before it.
    #[serde(default)]
    pub twin_less: f32,
    /// The steepest a bolt may meet a wall and slide along it rather than
    /// burst, in pixels into the wall a pixel along its face: a bolt fired
    /// down a lane goes down it. 0, no sliding, in a replay made before it.
    #[serde(default)]
    pub graze: f32,
    /// How high over its ground a bolt meets a wall, in pixels: where it is
    /// drawn, at the wizard's hand, so it bursts on a wall's art and not on
    /// the air above a wall's top edge (playtest, 2026-12-19). 0, its
    /// ground, in a replay made before it.
    #[serde(default)]
    pub wall_height: f32,
    pub firebolt: FireboltTuning,
    pub frost: FrostTuning,
    pub nova: NovaTuning,
    pub spark: SparkTuning,
    pub lance: LanceTuning,
    pub pot: PotTuning,
    pub holy: HolyTuning,
    pub thunder: ThunderTuning,
    pub blink: BlinkTuning,
    pub ward: WardTuning,
    /// The sweeps, which a replay made before them has none of: they are
    /// nothing there, as no seat could hold them.
    #[serde(default)]
    pub spikes: SpikesTuning,
    #[serde(default)]
    pub breath: BreathTuning,
    /// The ultimates, which a replay made before them has none of: no seat
    /// there is dealt one (`[picks] ultimate_from`).
    #[serde(default)]
    pub meteor: MeteorTuning,
    #[serde(default)]
    pub blizzard: BlizzardTuning,
    #[serde(default)]
    pub tempest: TempestTuning,
    #[serde(default)]
    pub rift: RiftTuning,
    #[serde(default)]
    pub quake: QuakeTuning,
    /// The support spells of 2026-12-16, none in a replay made before them.
    #[serde(default)]
    pub chains: ChainsTuning,
    #[serde(default)]
    pub haste: HasteTuning,
    /// The wind spells (2026-12-21). None in a tuning from before them.
    #[serde(default)]
    pub gust: GustTuning,
    #[serde(default)]
    pub tornado: TornadoTuning,
}

/// Chains: lobbed no farther than `range`, flying `flight` steps, it hurts
/// what it lands among by `damage` and leaves a circle of `reach` for `hold`
/// steps that holds every zombie in it where it stands, seen to every
/// `every` steps. No boss is held. Tremor holds longer.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChainsTuning {
    pub damage: u32,
    pub reach: f32,
    pub range: f32,
    pub flight: u32,
    pub hold: u32,
    pub every: u32,
    pub wait: u32,
}

/// Haste: a blast that quickens the wizard and every teammate up within
/// `reach` for `steps`: they walk `speed` faster, and their spells' waits
/// run a step more every `every` steps.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HasteTuning {
    pub reach: f32,
    pub steps: u32,
    pub speed: f32,
    pub every: u32,
    pub wait: u32,
}

/// Gust: all in a cone `range` long and `spread` radians either side of the
/// aim, with no wall between, is hurt a little and thrown back at `push`, and
/// hurt by `slam` where it slams into a wall or another (`[zombie.slam]`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GustTuning {
    pub damage: u32,
    pub range: f32,
    pub spread: f32,
    pub push: f32,
    pub slam: u32,
    pub wait: u32,
}

/// Tornado: thrown no farther than `range`, it wanders on at `drift` pixels a
/// second for `steps`, spinning what comes within `reach` at `spin` and
/// hurting it by `tick` every `every` steps; then it flings all it holds out
/// at `push`, to be hurt by `slam` where they slam.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TornadoTuning {
    pub damage: u32,
    pub reach: f32,
    pub range: f32,
    pub flight: u32,
    pub steps: u32,
    pub drift: f32,
    pub spin: f32,
    pub tick: u32,
    pub every: u32,
    pub push: f32,
    pub slam: u32,
    pub wait: u32,
}

/// The meteor: thrown no farther than `range`, it falls for `flight` steps,
/// then hurts all in `reach` by `damage` from above, throws them outward at
/// `push` and sets them burning for `burn`; it leaves fire of `patch_reach`
/// for `patch_steps` that hurts by `patch_damage` every `patch_every`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MeteorTuning {
    pub damage: u32,
    pub reach: f32,
    pub range: f32,
    pub flight: u32,
    pub burn: u32,
    pub push: f32,
    pub patch_reach: f32,
    pub patch_steps: u32,
    pub patch_damage: u32,
    pub patch_every: u32,
    pub wait: u32,
}

/// The blizzard: all in `reach` of the wizard are hurt by `damage` and frozen
/// for `freeze` steps (a brute or a knight `big` of it, the lich not); the
/// snow it leaves lasts `snow_steps` and slows what stands in it to `slow` of
/// its speed for `slow_steps`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlizzardTuning {
    pub damage: u32,
    pub reach: f32,
    pub freeze: u32,
    pub big: f32,
    pub snow_steps: u32,
    pub slow_steps: u32,
    pub slow: f32,
    pub wait: u32,
}

/// The tempest: a storm of `reach` no farther than `range`, lasting `steps`,
/// that strikes one zombie under it at random every `every` steps, by
/// `damage`, from above.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TempestTuning {
    pub range: f32,
    pub reach: f32,
    pub steps: u32,
    pub every: u32,
    pub damage: u32,
    pub wait: u32,
}

/// The rift: a tear no farther than `range` that drags every zombie in
/// `pull_reach` toward it at `pull` pixels a second for `steps`, hurting
/// them by `tick` every `every`; then all in `reach` are hurt by `damage` and
/// thrown out at `push`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RiftTuning {
    pub range: f32,
    pub pull_reach: f32,
    pub pull: f32,
    pub steps: u32,
    pub tick: u32,
    pub every: u32,
    pub reach: f32,
    pub damage: u32,
    pub push: f32,
    pub wait: u32,
}

/// The quake: a ring that runs out from the wizard to `reach` in `rise`
/// steps, hurting each zombie it passes under by `damage` and stunning it for
/// `stun` (a brute or a knight `big` of it, the lich not).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuakeTuning {
    pub reach: f32,
    pub rise: u32,
    pub damage: u32,
    pub stun: u32,
    pub big: f32,
    pub wait: u32,
}

/// Stone spikes: they break out of the ground from the wizard toward the
/// pointer, `length` long or to the first wall and `width` each side of the
/// line, the front reaching the end in `rise` steps; they stand `life` steps
/// in all. Each zombie they come up under is hurt and stunned for `stun`
/// steps, a brute or a knight for `big` of that, and the lich not at all.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpikesTuning {
    pub damage: u32,
    pub length: f32,
    pub width: f32,
    pub rise: u32,
    pub life: u32,
    pub stun: u32,
    pub big: f32,
    pub wait: u32,
}

/// Fire breath: while its button is held, a puff every `every` steps hurts
/// and sets burning each zombie in a cone `range` long and `spread` radians
/// either side of the aim, that no wall stands in front of. It breathes for
/// `steps` at most, and when it runs out or is let go its slot waits `wait`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BreathTuning {
    pub damage: u32,
    pub range: f32,
    pub spread: f32,
    pub every: u32,
    pub burn: u32,
    pub steps: u32,
    pub wait: u32,
}

/// Blink: the wizard leaps up to `range` toward the pointer, and is not
/// bitten for `guard` steps; a burst where it lands hurts and throws back.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlinkTuning {
    pub damage: u32,
    pub reach: f32,
    pub range: f32,
    pub push: f32,
    pub guard: u32,
    pub wait: u32,
}

/// Ward: a shield on the wizard and each teammate within `reach` that takes
/// the next `hits` bites or splashes for `steps`, each shattering in a burst
/// of cold.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WardTuning {
    pub reach: f32,
    pub hits: u32,
    pub steps: u32,
    pub damage: u32,
    pub burst_reach: f32,
    pub slow_steps: u32,
    pub slow: f32,
    pub wait: u32,
}

/// The thunderhead: a lob whose landing hurts a little and leaves a cloud
/// that strikes the nearest zombies under it every `strike_every` steps.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThunderTuning {
    pub damage: u32,
    pub reach: f32,
    pub range: f32,
    pub flight: u32,
    pub wait: u32,
    pub cloud_steps: u32,
    pub strike_damage: u32,
    pub strike_every: u32,
    pub strikes: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SparkTuning {
    pub damage: u32,
    pub speed: f32,
    pub wait: u32,
    pub life: u32,
    pub fan: f32,
    /// The jumps it makes from a zombie it struck to the nearest one it has
    /// not, and the farthest a jump goes.
    pub jumps: u32,
    pub jump_reach: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LanceTuning {
    pub damage: u32,
    pub speed: f32,
    pub wait: u32,
    pub life: u32,
    pub fan: f32,
    /// Zombies it goes through before it stops, with no Pierce.
    pub pierce: u32,
    /// How long it slows what it strikes, and the share of its speed kept.
    pub slow_steps: u32,
    pub slow: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PotTuning {
    /// What the burst does where it lands, and how far it reaches.
    pub damage: u32,
    pub reach: f32,
    pub range: f32,
    pub flight: u32,
    pub wait: u32,
    /// Steps what it hurts burns for.
    pub burn: u32,
    /// The fire it leaves: how long it lasts, and its damage every so many
    /// steps to each zombie in it.
    pub patch_steps: u32,
    pub patch_damage: u32,
    pub patch_every: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HolyTuning {
    /// The damage it does every `patch_every` steps to each zombie in it.
    pub damage: u32,
    pub reach: f32,
    pub wait: u32,
    /// How long the ring lasts.
    pub patch_steps: u32,
    pub patch_every: u32,
    /// The speed it throws a zombie in it outward at, in pixels a second.
    pub push: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FireboltTuning {
    pub damage: u32,
    pub speed: f32,
    /// Steps between two casts, and the steps a bolt flies.
    pub wait: u32,
    pub life: u32,
    /// The angle between two bolts of Twin's fan, in radians.
    pub fan: f32,
    /// Burst's reach round what a bolt strikes.
    pub burst_reach: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FrostTuning {
    pub damage: u32,
    /// The burst's radius where it lands.
    pub reach: f32,
    /// The farthest it is thrown, the steps it flies, and how long it slows.
    pub range: f32,
    pub flight: u32,
    pub slow_steps: u32,
    /// A slowed zombie's speed, as a share of its own.
    pub slow: f32,
    pub wait: u32,
    /// Rime's ice: the steps it lasts at a share of 1, and the steps between
    /// its chills of what stands on it.
    pub rime_steps: u32,
    pub rime_every: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NovaTuning {
    pub damage: u32,
    pub reach: f32,
    /// The speed a zombie is thrown back at, in pixels a second.
    pub push: f32,
    pub wait: u32,
    /// Pull's draw toward the middle, in pixels a second, and the steps it
    /// pulls before the throw.
    pub pull: f32,
    pub pull_steps: u32,
    /// Steps from a pulling nova's cast when nothing hurts its wizard: the
    /// pull, and a little after the throw while what it drew in flies.
    #[serde(default)]
    pub pull_guard: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ZombieTuning {
    /// What a spell's damage is taken from: a firebolt's is half of it.
    pub health: u32,
    pub speed: f32,
    /// How hard a crowd pushes apart, as a share of the speed.
    pub push: f32,
    /// Steps between two bites.
    pub bite_wait: u32,
    /// What a burn does: its damage, every so many steps.
    pub burn_damage: u32,
    pub burn_every: u32,
    /// A slam of what wind threw. None in a tuning from before the wind.
    #[serde(default)]
    pub slam: zombies::SlamTuning,
    /// A walker's lunge. A tuning from before it has none: no walker
    /// lunges.
    #[serde(default)]
    pub lunge: zombies::LungeTuning,
    /// The other kinds: a walker is the numbers above.
    pub runner: zombies::KindTuning,
    pub brute: zombies::KindTuning,
    pub spitter: zombies::KindTuning,
    pub knight: zombies::KindTuning,
    pub lich: zombies::KindTuning,
    /// The town's boss, and its charge and slam. None in a tuning from
    /// before it.
    #[serde(default)]
    pub butcher: zombies::KindTuning,
    #[serde(default)]
    pub charge: butcher::ChargeTuning,
    /// The keep's Hollow Rider (2026-12-19), and its riding. None in a
    /// tuning from before it, which has no riders.
    #[serde(default)]
    pub rider: zombies::KindTuning,
    /// The ghoul (2026-12-21), which climbs the edges of high ground, and
    /// how the dead go over an edge. None in a tuning from before them: no
    /// ghoul comes, and nothing drops or climbs.
    #[serde(default)]
    pub ghoul: zombies::KindTuning,
    #[serde(default)]
    pub climb: heights::ClimbTuning,
    #[serde(default)]
    pub riding: rider::RidingTuning,
    /// The bloater, the bone archer and the wraith, and the bloater's gas,
    /// the archer's bow and the wraith's fading. None in a tuning from
    /// before them: none of them comes.
    #[serde(default)]
    pub bloater: zombies::KindTuning,
    #[serde(default)]
    pub archer: zombies::KindTuning,
    #[serde(default)]
    pub wraith: zombies::KindTuning,
    #[serde(default)]
    pub gas: undead::GasTuning,
    #[serde(default)]
    pub bow: undead::BowTuning,
    #[serde(default)]
    pub fade: undead::FadeTuning,
    /// The second act's undead (2026-12-16): the bog dead of the fen, the
    /// barrow's grave knights, the witch doctor and its totems, and the
    /// barrow king; what the witch and the king do. None in a tuning from
    /// before them.
    #[serde(default)]
    pub bog: zombies::KindTuning,
    #[serde(default)]
    pub grave: zombies::KindTuning,
    #[serde(default)]
    pub witch: zombies::KindTuning,
    #[serde(default)]
    pub totem: zombies::KindTuning,
    #[serde(default)]
    pub king: zombies::KindTuning,
    #[serde(default)]
    pub witchcraft: witch::WitchcraftTuning,
    #[serde(default)]
    pub kingship: king::KingshipTuning,
    /// Chapter II's bosses (2026-12-19): the Mad Regent and the Jailer, and
    /// what each does.
    #[serde(default)]
    pub regent: zombies::KindTuning,
    #[serde(default)]
    pub jailer: zombies::KindTuning,
    #[serde(default)]
    pub regency: regent::RegencyTuning,
    #[serde(default)]
    pub jail: jailer::JailTuning,
    /// What share of a hit on a grave knight's shield gets through.
    #[serde(default)]
    pub shield_share: f32,
    /// What a spitter's bile does, a knight's armor, and what the lich casts.
    pub spit: zombies::SpitTuning,
    pub armor: zombies::ArmorTuning,
    pub cast: lich::CastTuning,
}

impl ZombieTuning {
    /// The numbers of `kind`, besides the walker's own: none for a walker.
    pub fn of(&self, kind: Kind) -> Option<&zombies::KindTuning> {
        match kind {
            Kind::Walker => None,
            Kind::Runner => Some(&self.runner),
            Kind::Brute => Some(&self.brute),
            Kind::Spitter => Some(&self.spitter),
            Kind::Knight => Some(&self.knight),
            Kind::Lich => Some(&self.lich),
            Kind::Butcher => Some(&self.butcher),
            Kind::Bloater => Some(&self.bloater),
            Kind::Archer => Some(&self.archer),
            Kind::Wraith => Some(&self.wraith),
            Kind::Bog => Some(&self.bog),
            Kind::Grave => Some(&self.grave),
            Kind::Witch => Some(&self.witch),
            Kind::Totem => Some(&self.totem),
            Kind::King => Some(&self.king),
            Kind::Regent => Some(&self.regent),
            Kind::Jailer => Some(&self.jailer),
            Kind::Rider => Some(&self.rider),
            Kind::Ghoul => Some(&self.ghoul),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WavesTuning {
    /// Zombies in a wave: `(base + growth * (wave - 1)) * (1 + per_wizard *
    /// (wizards - 1))`, rounded.
    pub base: u32,
    pub growth: u32,
    pub per_wizard: f32,
    /// The share of a wave of one wizard's that comes for a wizard alone in
    /// play (2026-12-21); a boss's health is not cut. 1, the whole of it, in
    /// a tuning from before it.
    #[serde(default = "whole")]
    pub lone: f32,
    /// Steps between two zombies coming in, the breather, and the wait before
    /// wave 1.
    pub every: u32,
    pub breather: u32,
    pub first: u32,
    /// Steps the game stands on a fall before the run starts again.
    pub fallen: u32,
    /// The most zombies on the map at once: the rest wait at the gates.
    pub most: u32,
    /// The share a walker's health grows each wave after the first.
    pub tougher: f32,
    /// The share zombies come in faster each wave after the first, and the
    /// fewest steps between two, however many wizards hold.
    pub quicker: f32,
    pub every_least: u32,
    /// The least share of a wave left to walkers when the other kinds' shares
    /// would take more (the second act's, 2026-12-16).
    #[serde(default)]
    pub walkers_least: f32,
    /// A boss's wave after the push that comes as it rises: `[waves.surge]`.
    /// None in a tuning from before it, whose boss's wave came all at once.
    #[serde(default)]
    pub surge: waves::SurgeTuning,
    /// The gates that take turns (2026-12-19), the keep's. None in a tuning
    /// from before them, whose gates are all open at once.
    #[serde(default)]
    pub turns: waves::TurnsTuning,
}

fn whole() -> f32 {
    1.0
}

impl Tuning {
    /// This tuning with no card of the two campaigns at a new run's start:
    /// every run is Chapter I, as before 2026-12-19. The tests' and the bots'
    /// tuning, so that a world made on the farm plays from its first step
    /// as it always did.
    pub fn chapter_one(mut self) -> Self {
        self.chapters.choose = 0;
        self
    }
}

impl Default for Tuning {
    /// The embedded `tuning.toml`. Panics if that file is not a complete tuning,
    /// which any test that makes a world would catch.
    fn default() -> Self {
        match parse_tuning(include_str!("../tuning.toml")) {
            Ok(tuning) => tuning,
            Err(error) => panic!("tuning.toml: {error}"),
        }
    }
}

/// A fact the game emits during a step, with the seat it is of.
///
/// As JSON: `{"type":"cast","by":0,"spell":"firebolt"}`.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    /// Seat `by` cast `spell`.
    Cast {
        by: u32,
        spell: Spell,
    },
    /// Seat `by` cast a nova that pulls: it draws in now, and its throw is a
    /// `Burst` of the nova when the pull ends.
    Pull {
        by: u32,
    },
    /// A lobbed spell of seat `by` landed and burst, or a pulling nova threw.
    Burst {
        by: u32,
        spell: Spell,
    },
    /// Zombie `zombie` is down, last hurt by seat `by`.
    ZombieDown {
        by: u32,
        zombie: u32,
    },
    /// Seat `by` dashed.
    Dashed {
        by: u32,
    },
    /// Walker `zombie` crouched to lunge at seat `on`'s wizard.
    Lunge {
        on: u32,
        zombie: u32,
    },
    /// Seat `on`'s wizard was bitten and has `hearts` left.
    Hurt {
        on: u32,
        hearts: u32,
    },
    /// Seat `on`'s wizard is down.
    Downed {
        on: u32,
    },
    /// Seat `on`'s wizard stood up again.
    Revived {
        on: u32,
    },
    /// Wave `wave` began, of `zombies` for `wizards` wizards.
    WaveStarted {
        wave: u32,
        zombies: u32,
        wizards: u32,
    },
    /// Wave `wave` was held.
    WaveHeld {
        wave: u32,
    },
    /// Every wizard was down: the section fell at wave `wave`.
    Fallen {
        wave: u32,
    },
    /// Seat `seat`'s wizard came into play; `heard` unless it was watching
    /// (its coming was heard then) or the match is just starting.
    Joined {
        seat: u32,
        heard: bool,
    },
    /// Seat `seat` came in during a wave and watches until it ends.
    Watching {
        seat: u32,
    },
    /// Seat `seat`'s player left, and its wizard is gone.
    Left {
        seat: u32,
    },
    /// The chapter's last wave is held and the way on is open.
    WayOpen {
        chapter: u32,
    },
    /// The team went on into chapter `chapter`, and the way shut behind them.
    WentOn {
        chapter: u32,
    },
    /// Seat `by` voted for `campaign` on a new run's card: 0 Chapter I, 1
    /// Chapter II (2026-12-19).
    Voted {
        by: u32,
        campaign: u32,
    },
    /// The card went and the run plays `campaign`.
    Chose {
        campaign: u32,
    },
    /// A ward that seat `by` cast took a hit for seat `on`.
    Warded {
        on: u32,
        by: u32,
    },
    /// A thunderhead of seat `by`'s struck.
    /// What seat `by`'s wind threw slammed into a wall or another zombie.
    Slam {
        by: u32,
    },
    Strike {
        by: u32,
    },
    /// A knight's armor took a hit of seat `by`'s.
    Clink {
        by: u32,
    },
    /// A spitter spat, and its bile landed.
    Spat,
    Splat,
    /// The lich rose at its slab, cast, raised `dead` of the fallen, and
    /// went down, and the run ended in the dawn.
    LichRose,
    Hexed,
    Raised {
        dead: u32,
    },
    LichDown,
    /// The butcher rose; lowered its head at seat `on`'s wizard; set off on
    /// its charge; raised its fists; slammed the ground or ran into a wall;
    /// and went down.
    ButcherRose,
    HeadDown {
        on: u32,
    },
    Charged,
    SlamRaised,
    Slammed,
    ButcherDown,
    /// A bloater burst in gas; a bone archer drew on seat `on`'s wizard; and
    /// it loosed.
    Popped,
    Drew {
        on: u32,
    },
    Loosed,
    /// The witch doctor rose; planted a totem; threw a doll at seat `on`'s
    /// wizard; a doll pinned seat `on`'s; it began to drum, and a ring of
    /// `dead` bog dead rose; and it fell.
    WitchRose,
    Planted,
    DollThrown {
        on: u32,
    },
    Pinned {
        on: u32,
    },
    Drumming,
    Drummed {
        dead: u32,
    },
    WitchDown,
    /// The barrow king rose; raised its sword at seat `on`'s wizard; swept;
    /// raised its foot; stamped; a stone broke; it rose from its throne; it
    /// is at bay; it called wraiths; and it fell, the run won.
    KingRose,
    SweepRaised {
        on: u32,
    },
    Swept,
    StampRaised,
    Stamped,
    StoneBroken,
    KingRisen,
    KingAtBay,
    Summoned,
    KingDown,
    /// Chapter II's bosses (2026-12-19). The Mad Regent rose; marked a
    /// decree through seat `on`'s wizard; the march began; it threw a purse
    /// and the coins landed; it raised its sceptre and swung; it left its
    /// throne; and it fell. The Jailer rose; turned its keys and `dead` got
    /// up; swung its chain at seat `on`'s wizard, threw its hook, and caught
    /// one; let the flood in; and fell, the run won.
    RegentRose,
    Decreed {
        on: u32,
    },
    Marched,
    GoldThrown,
    GoldLanded,
    SceptreRaised,
    Swung,
    RegentRisen,
    RegentDown,
    JailerRose,
    KeysTurned {
        dead: u32,
    },
    ChainSwung {
        on: u32,
    },
    HookThrown,
    Hooked {
        on: u32,
    },
    Flooded,
    JailerDown,
    /// The keep's gates (2026-12-19): a horn, gate `gate` opens soon; the
    /// gates turned, `gate` opened and `shut` shut.
    Horn {
        gate: u32,
    },
    GatesTurned {
        gate: u32,
        shut: u32,
    },
    /// The Hollow Rider (2026-12-19): `riders` came in at a gate; one
    /// lowered its lance at seat `on`'s wizard as it wheeled round; one set
    /// off at a gallop at seat `on`'s; rode one down; stumbled at a wall;
    /// and was thrown from its horse, to fight on foot. Its wave: the last
    /// rider is unhorsed.
    RidersCame {
        riders: u32,
    },
    Lowered {
        on: u32,
    },
    Galloped {
        on: u32,
    },
    Trampled {
        on: u32,
    },
    Stumbled,
    Unhorsed {
        by: u32,
    },
    RidersDown,
    /// Objectives (2026-12-21): a wave with the task `task` began; gate
    /// `gate` of the map's was shut at its winch; the task is done (the
    /// cart's: the dawn).
    TaskSet {
        task: objectives::Task,
    },
    GateShut {
        gate: u32,
    },
    TaskDone {
        task: objectives::Task,
    },
    /// A surge of `zombies` more is coming in at the gates in a boss's wave.
    Surge {
        zombies: u32,
    },
    /// Seat `by` took `choice` off its card; a new spell went in `slot`.
    Picked {
        by: u32,
        choice: Choice,
        slot: Option<u8>,
    },
    /// Seat `by`'s cast as its teammates hear it: `sound`, from where it
    /// stands, at `x`, `y` on the map, quieter the farther it is from them.
    /// The caster hears its own `Cast` in full; this is for the others.
    Heard {
        by: u32,
        sound: &'static str,
        x: f32,
        y: f32,
    },
    /// Seat `by` swapped the spells of two of its slots, between waves.
    Swapped {
        by: u32,
        from: u8,
        to: u8,
    },
}

/// The whole state of the game.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct World {
    pub rng: Rng,
    pub tuning: Tuning,
    /// The steps taken.
    pub tick: u32,
    /// The chapter the team is in, by its place in `chapters::CHAPTERS`.
    #[serde(default)]
    pub chapter: u32,
    pub map: Map,
    pub seats: [Seat; SEATS],
    /// Each seat's input of the last step.
    pub prev: [Input; SEATS],
    pub zombies: Vec<Zombie>,
    pub bolts: Vec<Bolt>,
    pub orbs: Vec<Orb>,
    /// Spitters' bile in the air.
    #[serde(default)]
    pub biles: Vec<zombies::Bile>,
    /// Bloaters' gas on the ground, and bone archers' arrows in the air.
    #[serde(default)]
    pub gases: Vec<undead::Gas>,
    #[serde(default)]
    pub arrows: Vec<undead::Arrow>,
    /// The witch doctor's dolls in the air, and the barrow's standing stones.
    #[serde(default)]
    pub dolls: Vec<witch::Doll>,
    #[serde(default)]
    pub stones: Vec<king::Stone>,
    /// The Mad Regent's decrees on the floor and its purses of gold, and the
    /// Jailer's hook in the air (Chapter II, 2026-12-19).
    #[serde(default)]
    pub decrees: Vec<regent::Decree>,
    #[serde(default)]
    pub golds: Vec<regent::Gold>,
    #[serde(default)]
    pub hooks: Vec<jailer::Hook>,
    /// The run as kept when the team came into the second act, for a save.
    #[serde(default)]
    pub kept: Option<saving::Kept>,
    /// The lich's hexes in the air, and where the dead fell for it to raise.
    #[serde(default)]
    pub hexes: Vec<lich::Hex>,
    #[serde(default)]
    pub graves: Vec<Vec2>,
    /// The task of the wave on now, if it has one (`objectives.rs`).
    #[serde(default)]
    pub objective: Option<objectives::Objective>,
    /// Fire and holy rings on the ground.
    pub patches: Vec<Patch>,
    /// Lines of stone spikes, rising and standing.
    #[serde(default)]
    pub spikes: Vec<spells::Spikes>,
    /// Cells of wheat on fire.
    #[serde(default)]
    pub fires: Vec<fields::Fire>,
    /// Flashes of light where a spell burst, for show.
    pub blasts: Vec<Blast>,
    /// Sparks for show, computed when drawn.
    pub bursts: Vec<Burst>,
    pub waves: Waves,
    pub ids: Ids,
}

impl World {
    /// A world on the map `map` with no seat in play and nothing on it: what
    /// a run starts from, and the stage the codex shows a spell on.
    pub fn on(map: &str, seed: u64, tuning: Tuning) -> World {
        World {
            rng: Rng::new(seed),
            waves: Waves::new(&tuning.waves),
            tuning,
            tick: 0,
            chapter: 0,
            map: Map::load::<Self>(map),
            seats: std::array::from_fn(|_| Seat::default()),
            prev: [Input::NONE; SEATS],
            zombies: Vec::new(),
            bolts: Vec::new(),
            orbs: Vec::new(),
            biles: Vec::new(),
            gases: Vec::new(),
            arrows: Vec::new(),
            dolls: Vec::new(),
            decrees: Vec::new(),
            golds: Vec::new(),
            hooks: Vec::new(),
            stones: Vec::new(),
            kept: None,
            hexes: Vec::new(),
            graves: Vec::new(),
            objective: None,
            patches: Vec::new(),
            spikes: Vec::new(),
            fires: Vec::new(),
            blasts: Vec::new(),
            bursts: Vec::new(),
            ids: Ids::new(),
        }
    }

    /// The seats whose wizard is in play: here and not watching.
    pub fn in_play(&self) -> impl Iterator<Item = (usize, &Seat)> {
        self.seats
            .iter()
            .enumerate()
            .filter(|(_, seat)| seat.in_play())
    }

    /// The wizards in play that are up, by seat.
    pub fn up(&self) -> impl Iterator<Item = (usize, &Wizard)> {
        self.in_play()
            .filter(|(_, seat)| !seat.wizard.down)
            .map(|(index, seat)| (index, &seat.wizard))
    }

    /// Where a seat's wizard stands when it comes into play: its own start.
    pub fn start_of(&self, seat: usize) -> Cell {
        let starts: Vec<Cell> = self.map.spawns_of("start").collect();
        starts[seat % starts.len()]
    }

    /// The map's box in pixels.
    pub fn bounds(&self) -> Rect {
        let (w, h) = self.map.cell_size();
        let (x, y) = self.map.at();
        Rect::new(
            x as f32,
            y as f32,
            (self.map.width() * w) as f32,
            (self.map.height() * h) as f32,
        )
    }
}

impl Game for World {
    const NAME: &'static str = "wizards";
    const TITLE: &'static str = "Wizards";
    const ICON: Option<&'static [u8]> = Some(include_bytes!("../icon.png"));
    const PLAYERS: u32 = SEATS as u32;
    const POINTER: bool = true;

    /// Shift dashes. A pad's X holds it, and by touch it has a button of its
    /// own above `A` (the engine's A156); the other keys `KEYS` lets in, Ctrl,
    /// the digits and the wheel, the game never reads.
    const KEYS: bool = true;
    const TOUCH_SHIFT: bool = true;

    /// The spells, the ultimate, the codex and the reticle, each bound to a
    /// key and a pad's button the player may change (A180): `controls.rs`.
    const ACTIONS: &'static [Action] = controls::ACTIONS;
    /// The codex, read from the menu Esc opens while the game is paused (the
    /// engine's A201).
    const PAGES: &'static [MenuPage] = &[MenuPage::new("codex", "Codex")];
    /// The menu is a spellbook: `menu.rs`.
    const MENU: MenuLook = menu::LOOK;
    /// What a player may earn (the engine's A206): `achievements.rs`.
    const ACHIEVEMENTS: &'static [Achievement] = achievements::ACHIEVEMENTS;
    /// A gamepad's right stick aims, as the mouse does.
    const AIM: bool = true;

    /// Its matches are found in the hub every game shares and played from
    /// player to player by rollback: a rollback game names no server (A140).
    const NETCODE: Netcode = Netcode::Rollback;

    /// A friend of a player in a running match may join it, in a seat no one has
    /// played or one a player left, and a host may start a match alone. The seat's
    /// input is `Input::AWAY` until the frame they are played from; the game then
    /// holds them watching until the wave ends.
    const JOIN_RUNNING: Joining = Joining::Friends;

    /// Every file in `assets/`, by its path from that folder,
    /// embedded with `include_bytes!`. A test fails on a file there that this list
    /// leaves out.
    const ASSETS: &'static [AssetFile<'static>] = &[
        AssetFile {
            name: "palette.txt",
            bytes: include_bytes!("../assets/palette.txt"),
        },
        AssetFile {
            name: "figures.sprites",
            bytes: include_bytes!("../assets/figures.sprites"),
        },
        AssetFile {
            name: "farm.map",
            bytes: include_bytes!("../assets/farm.map"),
        },
        AssetFile {
            name: "town.map",
            bytes: include_bytes!("../assets/town.map"),
        },
        AssetFile {
            name: "keep.map",
            bytes: include_bytes!("../assets/keep.map"),
        },
        AssetFile {
            name: "crypt.map",
            bytes: include_bytes!("../assets/crypt.map"),
        },
        AssetFile {
            name: "fen.map",
            bytes: include_bytes!("../assets/fen.map"),
        },
        AssetFile {
            name: "abbey.map",
            bytes: include_bytes!("../assets/abbey.map"),
        },
        AssetFile {
            name: "barrow.map",
            bytes: include_bytes!("../assets/barrow.map"),
        },
        AssetFile {
            name: "square.map",
            bytes: include_bytes!("../assets/square.map"),
        },
        AssetFile {
            name: "palace.map",
            bytes: include_bytes!("../assets/palace.map"),
        },
        AssetFile {
            name: "dungeon.map",
            bytes: include_bytes!("../assets/dungeon.map"),
        },
        AssetFile {
            name: "crossing.map",
            bytes: include_bytes!("../assets/crossing.map"),
        },
        AssetFile {
            name: "stage.map",
            bytes: include_bytes!("../assets/stage.map"),
        },
        AssetFile {
            name: "sounds.toml",
            bytes: include_bytes!("../assets/sounds.toml"),
        },
    ];

    type Tuning = Tuning;
    type Event = Event;
    type Frame = DrawList;

    fn new(seed: u64, tuning: Tuning) -> Self {
        let start = tuning.start.clone();
        let mut world = World::on(FARM, seed, tuning);
        picks::deal_kits(&mut world);
        // The host's seat is in from frame 0, so the first frame shows a
        // wizard; any other seat comes in with its first input.
        wizards::bring_in(&mut world, 0);
        if start != FARM {
            scenarios::build(&mut world, &start);
        }
        world
    }

    /// Seat 1 alone, the others away.
    fn step(&mut self, input: &Input, events: &mut Vec<Event>) {
        self.step_players(&[*input, Input::AWAY, Input::AWAY, Input::AWAY], events);
    }

    fn step_players(&mut self, inputs: &[Input], events: &mut Vec<Event>) {
        let mut held = [Input::AWAY; SEATS];
        for (slot, input) in held.iter_mut().zip(inputs) {
            *slot = *input;
        }
        self.tick = self.tick.wrapping_add(1);
        let tick = self.tick;
        self.bursts.retain(|burst| !burst.finished(tick));

        wizards::arrive_and_leave(self, &held, events);
        // The input as it came, kept as the last: a mouse that moved is told
        // from the stick's point written over it.
        let came = held;
        controls::read_sticks(self, &mut held);
        controls::read_mouse(self, &held);
        controls::next_reticle(self, &held);
        codex::step(self, &held);
        chapters::choose_step(self, &held, events);
        picks::take(self, &held, events);
        picks::swap(self, &held, events);
        waves::ready_step(self, &held);
        wizards::step(self, &held, events);
        spells::cast(self, &held, events);
        spells::cast_ultimates(self, &held, events);
        spells::step(self, events);
        fields::step(self);
        zombies::step(self, events);
        wizards::revive(self, events);
        waves::step(self, events);
        picks::deal(self);
        self.prev = came;
    }

    fn draw(&self, d: &mut DrawList) {
        self.draw_seat(0, d);
    }

    fn open_page(&mut self, seat: u32, _page: &str) {
        codex::open_paused(self, seat as usize);
    }

    fn step_page(&mut self, seat: u32, _page: &str, input: &Input, prev: &Input) -> PageStep {
        codex::step_paused(self, seat as usize, input, prev)
    }

    fn draw_menu(&self, seat: u32, menu: &MenuView, d: &mut DrawList) {
        menu::draw(self, seat as usize, menu, d);
    }

    fn menu_values(&self, seat: u32, action: &str) -> Option<MenuValues> {
        (action == "reticle").then(|| menu::reticles(self, seat as usize))
    }

    /// Each seat sees the farm around its own wizard, and its own hearts and
    /// spells.
    fn draw_seat(&self, seat: u32, d: &mut DrawList) {
        view::draw(self, seat as usize, d);
    }

    // The run is kept as the team comes into the fen, the second act.
    fn saves(event: &Event) -> bool {
        matches!(event, Event::WentOn { chapter } if *chapter == chapters::FEN)
    }

    fn save(&self) -> Option<Save> {
        Some(Save::of(&self.kept.clone().unwrap_or_default()))
    }

    fn load(seed: u64, tuning: Tuning, save: &Save) -> Result<Self, String> {
        let kept: saving::Kept = save.read()?;
        Ok(saving::load(World::new(seed, tuning), &kept))
    }

    const SLOTS: u32 = 3;

    fn summary(&self) -> Option<String> {
        Some(self.kept.clone().unwrap_or_default().summary())
    }

    fn draw_cursor(&self, seat: u32, pointer: Option<(i32, i32)>, d: &mut DrawList) {
        // A seat that aims with a pad's stick has its reticle where the stick
        // points, and not where a mouse lying by is.
        let stick = controls::stick_pointer(self, seat as usize);
        view::cursor(self, seat as usize, stick.or(pointer), d);
    }

    fn sound(event: &Event) -> Option<&'static str> {
        Self::sound_seat(event, 0)
    }

    /// Each seat hears its own casts, hits and fall; everyone hears the waves,
    /// a teammate stood up, and a friend dropping in or leaving.
    fn sound_seat(event: &Event, seat: u32) -> Option<&'static str> {
        match *event {
            Event::Cast { by, spell } if by == seat => Some(spells::cast_sound(spell)),
            Event::Pull { by } if by == seat => Some("pull"),
            // A teammate's cast, from where it stood.
            Event::Heard { by, sound, .. } if by != seat => Some(sound),
            // An ultimate's landing is heard by all.
            Event::Burst {
                spell: Spell::Meteor,
                ..
            } => Some("meteor_land"),
            Event::Burst {
                spell: Spell::Rift, ..
            } => Some("rift_burst"),
            Event::Burst { by, spell } if by == seat => Some(match spell {
                Spell::Nova => "nova",
                Spell::Pot => "pot_burst",
                Spell::Thunder => "thunder_burst",
                Spell::Chains => "chains_burst",
                Spell::Tornado => "tornado",
                _ => "frost_burst",
            }),
            Event::ZombieDown { by, .. } if by == seat => Some("zombie_down"),
            Event::Hurt { on, .. } if on == seat => Some("hurt"),
            Event::Dashed { by } if by == seat => Some("dash"),
            // Only the one it is coming for hears a walker crouch.
            Event::Lunge { on, .. } if on == seat => Some("lunge"),
            Event::Downed { on } if on == seat => Some("downed"),
            Event::Revived { .. } => Some("revived"),
            Event::WaveStarted { .. } => Some("wave_start"),
            Event::WaveHeld { .. } => Some("wave_held"),
            Event::Fallen { .. } => Some("fallen"),
            Event::Picked { by, .. } if by == seat => Some("picked"),
            Event::Voted { by, .. } if by == seat => Some("picked"),
            Event::Swapped { by, .. } if by == seat => Some("picked"),
            Event::Clink { by } if by == seat => Some("clink"),
            Event::Strike { by } if by == seat => Some("strike"),
            Event::Slam { by } if by == seat => Some("slammed"),
            Event::Warded { on, by } if on == seat || by == seat => Some("ward_break"),
            Event::Spat => Some("spit"),
            Event::WayOpen { .. } => Some("way_open"),
            Event::WentOn { .. } => Some("went_on"),
            Event::Splat => Some("splat"),
            Event::LichRose => Some("lich_rose"),
            Event::Hexed => Some("hex"),
            Event::Raised { .. } => Some("raised"),
            Event::LichDown => Some("dawn"),
            Event::ButcherRose => Some("butcher_rose"),
            // Only the one it lowers its head at hears it snort.
            Event::HeadDown { on } if on == seat => Some("head_down"),
            Event::Charged => Some("charge"),
            Event::SlamRaised => Some("slam_raised"),
            Event::Slammed => Some("slam"),
            Event::ButcherDown => Some("butcher_down"),
            Event::Popped => Some("pop"),
            // Only the one it draws on hears the bow creak.
            Event::Drew { on } if on == seat => Some("bow_draw"),
            Event::Loosed => Some("loose"),
            Event::WitchRose => Some("witch_rose"),
            Event::Planted => Some("planted"),
            Event::DollThrown { on } if on == seat => Some("doll_thrown"),
            Event::Pinned { .. } => Some("pinned"),
            Event::Drumming => Some("drumming"),
            Event::Drummed { .. } => Some("bog_rose"),
            Event::WitchDown => Some("witch_down"),
            Event::RegentRose => Some("regent_rose"),
            Event::Decreed { .. } => Some("decree"),
            Event::Marched => Some("march"),
            Event::GoldThrown => Some("pot_throw"),
            Event::GoldLanded => Some("coins"),
            Event::SceptreRaised => Some("slam_raised"),
            Event::Swung => Some("swept"),
            Event::RegentRisen => Some("king_risen"),
            Event::RegentDown => Some("regent_down"),
            Event::JailerRose => Some("jailer_rose"),
            Event::KeysTurned { .. } => Some("keys"),
            Event::ChainSwung { on } if on == seat => Some("chains_throw"),
            Event::HookThrown => Some("chains_throw"),
            Event::Hooked { .. } => Some("chains_burst"),
            Event::Flooded => Some("flood"),
            Event::Horn { .. } => Some("horn"),
            Event::GatesTurned { .. } => Some("gate_turn"),
            // Only the one a rider wheels at hears its lance come down, and
            // the hooves of its gallop.
            Event::Lowered { on } if on == seat => Some("lower_lance"),
            Event::Galloped { on } if on == seat => Some("hooves"),
            Event::Stumbled => Some("stumble"),
            Event::Unhorsed { .. } => Some("unhorsed"),
            Event::RidersDown => Some("riders_down"),
            Event::TaskSet { .. } => Some("horn"),
            Event::GateShut { .. } => Some("gate_turn"),
            Event::TaskDone { task: objectives::Task::Cart } => Some("dawn"),
            Event::TaskDone { .. } => Some("way_open"),
            Event::JailerDown => Some("dawn"),
            Event::KingRose => Some("king_rose"),
            Event::SweepRaised { on } if on == seat => Some("sweep_raised"),
            Event::Swept => Some("swept"),
            Event::StampRaised => Some("slam_raised"),
            Event::Stamped => Some("slam"),
            Event::StoneBroken => Some("stone_broken"),
            Event::KingRisen => Some("king_risen"),
            Event::KingAtBay => Some("king_at_bay"),
            Event::Summoned => Some("summoned"),
            Event::KingDown => Some("king_down"),
            Event::Joined { heard: true, .. } | Event::Watching { .. } => Some("joined"),
            Event::Left { .. } => Some("left"),
            _ => None,
        }
    }

    fn sound_at(event: &Event) -> Option<(f32, f32)> {
        match *event {
            Event::Heard { x, y, .. } => Some((x, y)),
            _ => None,
        }
    }

    /// Each seat hears from the middle of its own view, where its wizard is.
    fn ear(&self, seat: u32) -> Option<(f32, f32)> {
        let middle = view::camera_of(self, seat as usize)
            + vec2(view::CANVAS_W / 2.0, view::CANVAS_H / 2.0);
        Some((middle.x, middle.y))
    }

    /// A teammate's cast carries about a canvas: at the edge of the view a
    /// third quieter, half a view past it silent.
    const HEARING: f32 = 320.0;

    fn set_tuning(&mut self, tuning: Tuning) {
        self.tuning = tuning;
    }

    fn check_invariants(&self) -> Result<(), String> {
        let bounds = self.bounds();
        for (index, seat) in self.seats.iter().enumerate() {
            let wizard = &seat.wizard;
            if !seat.in_play() {
                continue;
            }
            let most = seat.hearts_most(&self.tuning, self.chapter);
            if wizard.hearts > most {
                return Err(format!(
                    "seat {index}'s wizard has {} hearts, more than {most}",
                    wizard.hearts
                ));
            }
            if !bounds.contains_rect(wizard.body.rect()) {
                return Err(format!(
                    "seat {index}'s wizard at ({}, {}) is off the map",
                    wizard.body.x, wizard.body.y
                ));
            }
            if wizard.down != (wizard.hearts == 0) {
                return Err(format!(
                    "seat {index}'s wizard is down {} with {} hearts",
                    wizard.down, wizard.hearts
                ));
            }
            // Over an edge of high ground it is in the air, till it lands.
            let over = |kind: &str| wizard.hop.is_some() && heights::EDGES.contains(&kind);
            if let Some((cell, kind)) = (self.map.cells_in(wizard.body.rect()).iter())
                .find(|(cell, kind)| self.map.is_solid(*cell) && !over(kind))
            {
                return Err(format!(
                    "seat {index}'s wizard at ({}, {}) overlaps {kind} cell {cell}",
                    wizard.body.x, wizard.body.y
                ));
            }
        }
        for zombie in &self.zombies {
            if !bounds.contains(zombie.body.center()) {
                return Err(format!(
                    "zombie {} at ({}, {}) is off the map",
                    zombie.id, zombie.body.x, zombie.body.y
                ));
            }
        }
        if self.hexes.len() > lich::MOST_HEXES || self.graves.len() > lich::MOST_GRAVES {
            return Err(format!(
                "{} hexes and {} graves, more than {} and {}",
                self.hexes.len(),
                self.graves.len(),
                lich::MOST_HEXES,
                lich::MOST_GRAVES
            ));
        }
        if self.zombies.iter().filter(|z| z.kind == Kind::Lich).count() > 1 {
            return Err("two liches".to_string());
        }
        if self.zombies.iter().filter(|z| z.kind == Kind::Butcher).count() > 1 {
            return Err("two butchers".to_string());
        }
        if self.dolls.len() > witch::MOST_DOLLS {
            return Err(format!("{} dolls in the air", self.dolls.len()));
        }
        if self.decrees.len() > regent::MOST_DECREES
            || self.golds.len() > regent::MOST_GOLDS
            || self.hooks.len() > jailer::MOST_HOOKS
        {
            return Err("too many decrees, purses or hooks".to_string());
        }
        for kind in [Kind::Witch, Kind::King, Kind::Regent, Kind::Jailer] {
            if self.zombies.iter().filter(|z| z.kind == kind).count() > 1 {
                return Err(format!("two of {kind:?}"));
            }
        }
        if self.seats.iter().any(|seat| seat.fourth && !chapters::in_act_two(self)) {
            return Err("a fourth slot before the second act".to_string());
        }
        if self.gases.len() > undead::MOST_GASES || self.arrows.len() > undead::MOST_ARROWS {
            return Err(format!(
                "{} clouds of gas and {} arrows, more than {} and {}",
                self.gases.len(),
                self.arrows.len(),
                undead::MOST_GASES,
                undead::MOST_ARROWS
            ));
        }
        if self.biles.len() > zombies::MOST_BILES {
            return Err(format!(
                "{} biles in the air, more than {}",
                self.biles.len(),
                zombies::MOST_BILES
            ));
        }
        for (index, bile) in self.biles.iter().enumerate() {
            if self.biles[..index]
                .iter()
                .any(|other| other.at_seat == bile.at_seat)
            {
                return Err(format!(
                    "two lobs of bile at seat {}: one at a time",
                    bile.at_seat
                ));
            }
        }
        if self.zombies.len() > self.tuning.waves.most as usize {
            return Err(format!(
                "{} zombies, more than {}",
                self.zombies.len(),
                self.tuning.waves.most
            ));
        }
        for pair in self.zombies.windows(2) {
            if pair[0].id >= pair[1].id {
                return Err(format!(
                    "zombie {} comes after zombie {}: ids go up in the order they came",
                    pair[1].id, pair[0].id
                ));
            }
        }
        for (index, seat) in self.seats.iter().enumerate() {
            for slot in &seat.slots {
                for upgrade in Upgrade::ALL {
                    let most = self.tuning.upgrades.of(upgrade).most;
                    if slot.rank(upgrade) > most {
                        return Err(format!(
                            "seat {index}'s {:?} has {} ranks of {upgrade:?}, more than {most}",
                            slot.spell,
                            slot.rank(upgrade)
                        ));
                    }
                    if slot.rank(upgrade) > 0 && !upgrade.fits(slot.spell) {
                        return Err(format!(
                            "seat {index}'s {:?} holds {upgrade:?}, which does not fit it",
                            slot.spell
                        ));
                    }
                }
            }
            if usize::from(seat.codex.row) >= seat.codex.page.rows() {
                return Err(format!(
                    "seat {index}'s codex is on row {} of {:?}, which has {}",
                    seat.codex.row,
                    seat.codex.page,
                    seat.codex.page.rows()
                ));
            }
            if seat.codex.open && !seat.here {
                return Err(format!("seat {index} is away with its codex open"));
            }
            if seat.picked > self.waves.level {
                return Err(format!(
                    "seat {index} made {} picks at level {}",
                    seat.picked, self.waves.level
                ));
            }
        }
        let ice = self
            .patches
            .iter()
            .filter(|patch| patch.spell == Spell::Frost);
        let ice = ice.count();
        if ice > spells::MOST_ICE || self.patches.len() - ice > spells::MOST_PATCHES {
            return Err(format!(
                "{} patches on the ground, {ice} of them ice",
                self.patches.len()
            ));
        }
        if let Some(burst) = self.bursts.iter().find(|burst| burst.finished(self.tick)) {
            return Err(format!("a finished burst is kept: {burst:?}"));
        }
        Ok(())
    }

    fn achievements(&self, seat: u32, earned: &mut Earned) {
        achievements::say(self, seat as usize, earned);
    }

    fn goals(&self, goals: &mut Goals) {
        goals.reach("a_zombie_down", self.waves.downed >= 1);
        goals.reach("wave_1_held", self.waves.held >= 1);
        goals.reach("wave_3_held", self.waves.held >= 3);
        goals.reach("a_wizard_down", self.waves.wizards_downed >= 1);
        goals.reach("a_revive", self.waves.revives >= 1);
        goals.reach("a_fall", self.waves.falls >= 1);
        goals.reach("a_pick", self.seats.iter().any(|seat| seat.picked >= 1));
        let new_spell = |seat: &Seat| {
            (seat.slots.iter())
                .any(|slot| !matches!(slot.spell, Spell::Firebolt | Spell::Frost | Spell::Nova))
        };
        goals.reach("a_new_spell", self.seats.iter().any(new_spell));
        goals.reach(
            "the_way_open",
            self.waves.phase == Phase::Way || self.chapter >= 1,
        );
        goals.reach("the_town", self.chapter >= 1);
        goals.reach("the_keep", self.chapter >= 2);
        goals.reach("the_crypt", self.chapter >= 3);
        goals.reach(
            "the_lich_risen",
            lich::lich(self).is_some() || self.waves.won >= 1,
        );
        goals.reach("the_dawn", self.waves.won >= 1);
    }

    /// Where the run is, for `sim search`: the chapter, the wave and the
    /// first wizard's 16-pixel cell, and of two states there the one with more
    /// waves held, then more zombies downed, then more hearts.
    fn place(&self, place: &mut Place) {
        let first = self.in_play().next().map(|(_, seat)| &seat.wizard);
        let feet = first.map_or(Vec2::ZERO, |wizard| wizard.center());
        place.key("chapter", self.chapter as i32);
        place.key("wave", self.waves.wave as i32);
        place.key("x", (feet.x / 16.0) as i32);
        place.key("y", (feet.y / 16.0) as i32);
        place.quality("held", self.waves.held as i32);
        place.quality("downed", self.waves.downed as i32);
        place.quality("hearts", first.map_or(0, |wizard| wizard.hearts as i32));
        // Its dot on the search's picture: the map squeezed to the canvas, a
        // plan of where the places are, not over the panel's drawn frame,
        // which is one state's own view.
        let bounds = self.bounds();
        let dot = vec2(
            (feet.x - bounds.x) * view::CANVAS_W / bounds.w.max(1.0),
            (feet.y - bounds.y) * view::CANVAS_H / bounds.h.max(1.0),
        );
        place.at(dot.x as i32, dot.y as i32);
    }

    /// What random buttons rarely do, for `sim search` and `sim fuzz`, as the
    /// first seat: with the codex open, shut it, since random buttons open it
    /// and a wizard who reads does nothing else; with the card up, click one
    /// of its three panels and put a new spell in the third slot; in a fight,
    /// aim at a zombie on its screen and cast at it for half a second, walking
    /// one way or none.
    fn next_move(&self, rng: &mut Rng) -> Option<Move> {
        if codex::open(self, 0) {
            let start = Input {
                start: true,
                ..Input::NONE
            };
            let script = Script::new().then(Input::NONE, 1).then(start, 2);
            return Some(Move::new(script));
        }
        if !self.seats[0].in_play() {
            return None;
        }
        let press = |pointer: (i32, i32), click: bool, a: bool| {
            let held = Input {
                a,
                pointer: Some(pointer),
                ..Input::NONE
            };
            if click { held.holding(controls::SLOT_1) } else { held }
        };
        if picks::card_up(self, 0) {
            let panel = picks::PANELS[rng.index(picks::CHOICES)].center();
            let at = (panel.x as i32, panel.y as i32);
            let script = Script::new()
                .then(press(at, true, false), 2)
                .then(press(at, false, false), 3)
                .then(press(at, false, true), 2)
                .then(press(at, false, false), 1);
            return Some(Move::new(script));
        }
        // Only a zombie on the first seat's screen: a player's pointer is
        // never off the canvas.
        let camera = view::camera_of(self, 0);
        let canvas = Rect::new(0.0, 0.0, view::CANVAS_W, view::CANVAS_H);
        let seen: Vec<Vec2> = (self.zombies.iter())
            .map(|zombie| zombie.body.center() - camera)
            .filter(|on| canvas.contains(*on))
            .collect();
        if seen.is_empty() {
            return None;
        }
        let on = seen[rng.index(seen.len())];
        let at = (on.x as i32, on.y as i32);
        let way = rng.index(5);
        let second = rng.index(4) == 0;
        let mut held = Input {
            right: way == 0,
            left: way == 1,
            down: way == 2,
            up: way == 3,
            a: rng.index(6) == 0,
            pointer: Some(at),
            ..Input::NONE
        }
        .holding(controls::SLOT_1);
        if second {
            held = held.holding(controls::SLOT_2);
        }
        Some(Move::new(Script::new().then(held, 30)))
    }
}
