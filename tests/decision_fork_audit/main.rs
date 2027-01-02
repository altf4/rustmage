//! End-to-end coverage of every decision, including forced continuations.
//! Start from registered decks and use only public mutators. The independent
//! reference supplies the script and proposed moves, never the live matches.
use DecisionKind as K;
use Player::{P0, P1};
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};
use std::collections::{BTreeMap, BTreeSet};

mod aer_black_red_effects;
mod aer_counter_receipts;
mod aer_crew;
mod aer_destruction;
mod aer_energy;
mod aer_grant;
mod aer_green_effects;
mod aer_loss;
mod akh_choices;
mod akh_combat;
mod akh_counter_limited_cast;
mod akh_cycling;
mod akh_damage;
mod akh_embalm_copy;
mod akh_fallback;
mod akh_opponent_choices;
mod akh_search;
mod announcements;
mod batches;
mod bfz_awaken;
mod bfz_colorless_grant;
mod bfz_exile_lands;
mod bfz_isolation;
mod bfz_prevention;
mod bfz_processor;
mod bng_choice;
mod bng_combat;
mod bng_tribute;
mod combat;
mod components;
mod counters;
mod departures;
mod dgm_casts;
mod dgm_combat;
mod dgm_copies;
mod dgm_creatures;
mod dgm_draw;
mod dgm_events;
mod dgm_fuse;
mod dgm_graveyard;
mod dgm_library;
mod dgm_links;
mod dgm_names;
mod dgm_random;
mod dgm_sacrifice;
mod dgm_turn;
mod dom_black_red;
mod dom_blue_gold;
mod dom_green;
mod draft;
mod effect_forms;
mod entrants;
mod entry_forms;
mod fixture;
mod funding;
mod grn_black;
mod grn_dimir;
mod grn_guilds;
mod grn_izzet;
mod hands;
mod hou_aftermath;
mod hou_combat;
mod hou_eternalize;
mod hou_green;
mod hou_white;
mod interruptions;
mod kld_counter_payment;
mod kld_dubious;
mod kld_library;
mod kld_outcomes;
mod kld_rashmi;
mod kld_scry;
mod kld_spells;
mod kld_turn;
mod ktk_activation;
mod ktk_exile;
mod ktk_turns;
mod layout;
mod library;
mod links;
mod m14_casting;
mod m14_choices;
mod m15_chandra;
mod m15_copy;
mod m15_predicaments;
mod m15_tormentor;
mod m19_black_red;
mod m19_blue_gold;
mod m19_combat;
mod m19_white_artifact;
mod mana;
mod ogw_punishment;
mod ogw_surge;
mod ogw_zones;
mod piles;
mod pregame;
mod replacement_forms;
mod resolution;
mod rix_ascend;
mod rix_blue;
mod routes;
mod searches;
mod soi_library;
mod soi_madness;
mod soi_mill;
mod soi_resolution_cast;
mod ths_choices;
mod ths_combat;
mod ths_returns;
mod tokens;
mod xln_artifact_combat;
mod xln_black_red;
mod xln_green_gold;
mod xln_white_blue;
use fixture::*;

#[test]
fn ths_replay_of_sacrifice_replacements_and_delayed_returns() {
    let mut audit = Audit::default();
    ths_returns::exercise(&mut audit);
    audit.check(&[
        K::Targets,
        K::AdditionalCost,
        K::ZoneReplacement,
        K::EntryTimestamp,
    ]);
}

#[test]
fn bfz_awaken_replay() {
    let mut audit = Audit::default();
    bfz_awaken::exercise(&mut audit);
    audit.check(&[K::Targets, K::PayCosts]);
}

#[test]
fn bfz_colorless_grant_replay() {
    let mut audit = Audit::default();
    bfz_colorless_grant::exercise(&mut audit);
    audit.check(&[K::Targets]);
}

#[test]
fn bfz_isolation_targets_replay() {
    let mut audit = Audit::default();
    bfz_isolation::exercise(&mut audit);
    audit.check(&[K::X, K::Targets, K::PayCosts]);
}

#[test]
fn bfz_prevention_ordering_replay() {
    let mut audit = Audit::default();
    bfz_prevention::exercise(&mut audit);
    audit.check(&[K::Replacement]);
}

#[test]
fn ogw_surge_replay() {
    let mut audit = Audit::default();
    ogw_surge::exercise(&mut audit);
    audit.check(&[K::X, K::Targets, K::PayCosts]);
}

#[test]
fn soi_library_replay() {
    let mut audit = Audit::default();
    soi_library::exercise(&mut audit);
    audit.check(&[
        K::EffectSearch,
        K::EffectChoice,
        K::EffectOptional,
        K::LinkedChoice,
        K::X,
    ]);
}

#[test]
fn soi_mill_replay() {
    let mut audit = Audit::default();
    soi_mill::exercise(&mut audit);
    audit.check(&[K::CastCosts, K::AdditionalCost]);
}

#[test]
fn soi_resolution_cast_replay() {
    let mut audit = Audit::default();
    soi_resolution_cast::exercise(&mut audit);
    audit.check(&[K::Targets, K::ResolutionCasts]);
}

#[test]
fn soi_madness_replay() {
    let mut audit = Audit::default();
    soi_madness::exercise(&mut audit);
    audit.check(&[K::ResolutionCasts, K::X]);
}

#[derive(Default)]
struct Audit {
    visits: BTreeMap<K, usize>,
    forced: usize,
    actors: [usize; 2],
    timings: bool,
}

impl Audit {
    fn check(&self, required: &[K]) {
        let missing: Vec<_> = required
            .iter()
            .filter(|k| !self.visits.contains_key(k))
            .collect();
        eprintln!(
            "Verified {} forks, {} forced. Per seat {:?}. Kinds {:?}",
            self.actors.iter().sum::<usize>(),
            self.forced,
            self.actors,
            self.visits
        );
        assert!(
            missing.is_empty(),
            "no verified continuation for {missing:?}"
        );
    }
}

// Each family fails unless its required decisions were actually answered in
// reconstructed worlds. A new Pending variant also needs a played fixture.
macro_rules! families {
    ($($group:ident: [$($kind:ident),+ $(,)?]),+ $(,)?) => {
        $(
            #[test]
            fn $group() {
                let mut audit = Audit {
                    timings: std::env::var("RUSTMAGE_FORK_TIMINGS").is_ok_and(|v| v == "1"),
                    ..Audit::default()
                };
                $group::exercise(&mut audit);
                audit.check(&[$(K::$kind),+]);
            }
        )+
        #[test]
        fn every_kind_has_a_fixture() {
            let assigned = [$($(K::$kind,)+)+];
            let covered = BTreeSet::from(assigned);
            assert_eq!(covered.len(), assigned.len(), "duplicate decision assignment");
            let all = BTreeSet::from_iter(K::ALL.iter().copied());
            assert_eq!(covered, all);
        }
    }
}
families! {
    dgm_creatures: [EntryUnleash],
    bfz_processor: [ProcessExile],
    bng_tribute: [EntryTributeOrder, EntryTribute],
    ktk_turns: [SpendTurnSkip],
    hands: [HandCardChoice],
    m15_predicaments: [GuessManaValue],
    kld_counter_payment: [PlayerCounterAmount],
    kld_turn: [UntapStepSelection],
    xln_black_red: [RevealedLibraryLifeChoice],
    links: [LinkedExile, RevealedLinkedPlay],
    piles: [LinkedChoice],
    searches: [HandLibrarySearch, LibraryGraveyardSearch, EffectSearch],
    library: [
        Explore,
        Manifest,
        MilledSelection,
        RecoverMilled,
        TargetLibrary,
        EffectLibrary,
        EffectLibrarySelection,
        RevealedDiscard,
        MiracleReveal,
        ResolutionCasts,
    ],
    batches: [
        EntryBatchCopy,
        EntryTimestamp,
        EntryReplacementEntrant,
        EntryDevour,
        AuraEntry,
    ],
    entrants: [
        EntryCopy,
        EntryExile,
        EntryRiot,
        EntryLife,
        EntryBehold,
        EntryReplacement,
    ],
    entry_forms: [EntryValue],
    replacement_forms: [Replacement],
    aer_loss: [GameLossReplacement],
    tokens: [
        CreatedToken,
        CopiedSagaLore,
        Endure,
        EquipmentAttachment,
        Role,
        Dungeon,
        DungeonRoom,
    ],
    components: [MeldOrdering, MergeOrdering, MutationPlacement, Legend],
    interruptions: [
        AsTransform,
        LifeLossReplacement,
        LifeGainReplacement,
        ZoneReplacement,
    ],
    effect_forms: [EffectChoice],
    grn_dimir: [SurveilIncrease],
    grn_izzet: [CastCreatureTypeChoice],
    departures: [
        SneakReturnCost,
        WebSlingingReturnCost,
        BeamMeUpReturnCost,
        Mobilize,
        HandDefender,
        EntryAttackingDefender,
        OrderTriggers,
    ],
    routes: [
        PlotX,
        PlotPayment,
        FaceUpPayment,
        RoomUnlockPayment,
        RoomChoice,
        SpellCost,
        ActivationCost,
        Modes,
        LibraryCastPermission,
        Crew,
        Saddle,
    ],
    funding: [
        Improvise,
        Convoke,
        WaterbendCost,
        Waterbend,
        CreatureTapPayment,
        Delve,
        Harmonize,
        EvidenceIntent,
        Evidence,
        ForageMethod,
        Forage,
    ],
    announcements: [
        BlightIntent,
        BlightPayment,
        TeamworkIntent,
        TeamworkPayment,
        Casualty,
        CasualtyPayment,
        CastBehold,
        BeholdCost,
        Gift,
        Kicker,
        Offspring,
        Defiler,
        Conspire,
        ConspirePayment,
        Bargain,
        BeholdType,
        CastCosts,
        AdditionalCost,
        Retarget,
        SpellCopyOrder,
    ],
    mana: [X, EffectMana, ManaLotSpend, ManaRollback, ManaExpiryReplacement, ManaProductionReplacement],
    counters: [
        TargetAmount,
        TargetCounterRemoval,
        SourceCounterAmount,
        SourceCounterKind,
        TargetExistingCounterKindToPut,
        TargetCounterKindToPut,
        AdjustTargetCounters,
        EntrantCounterKind,
        Proliferate,
    ],
    resolution: [
        ResolutionColor,
        ResolutionColors,
        ResolutionCardType,
        ResolutionPermanentType,
        ResolutionBasicLandType,
        ResolutionTextChange,
        CreatureTypeChoice,
        CardName,
        LandCardName,
        PowerThreshold,
        SacrificeNumber,
        ManaValueParity,
        TokenChoice,
        ResolutionX,
        ResolutionMana,
        ResolutionLife,
        EffectOptional,
        KeywordChoice,
        ConniveOrder,
        EffectDiscard,
        Targets,
        PayCosts,
    ],
    pregame: [
        Mulligan,
        Bottom,
        OpeningHand,
        Priority,
        CompanionChoice,
        CompanionPayment,
        OptionalSearch,
        OutsideGameChoice,
        OutsideSourcePlay,
        LegendarySplitSearch,
        OutsideEntryReplacement,
    ],
    combat: [
        Attackers,
        AttackExert,
        AttackPayment,
        Enlist,
        Blockers,
        BlockPayment,
        Damage,
        DamageSource,
        UntapStepChoice,
        Discard,
    ],
}

#[test]
fn m19_blue_gold_forks() {
    let mut audit = Audit::default();
    m19_blue_gold::exercise(&mut audit);
    audit.check(&[K::ResolutionCasts, K::EntryReplacement]);
}

#[test]
fn m19_combat_forks() {
    let mut audit = Audit::default();
    m19_combat::exercise(&mut audit);
    audit.check(&[K::EffectLibrarySelection, K::Targets]);
}

#[test]
fn m19_black_red_forks() {
    let mut audit = Audit::default();
    m19_black_red::exercise(&mut audit);
    audit.check(&[K::EffectChoice]);
}

#[test]
fn m19_white_artifact_forks() {
    let mut audit = Audit::default();
    m19_white_artifact::exercise(&mut audit);
    audit.check(&[K::Targets, K::ResolutionCasts]);
}

#[test]
fn dom_blue_gold_forks() {
    let mut audit = Audit::default();
    dom_blue_gold::exercise(&mut audit);
    audit.check(&[
        K::EffectLibrarySelection,
        K::EffectChoice,
        K::ZoneReplacement,
        K::EffectMana,
    ]);
}

#[test]
fn rix_fixed_and_variable_resolution_mana_forks() {
    let mut audit = Audit::default();
    rix_blue::exercise(&mut audit);
    audit.check(&[K::ResolutionMana, K::ResolutionX, K::Replacement]);
}

#[test]
fn rix_citys_blessing_legend_fork() {
    let mut audit = Audit::default();
    rix_ascend::exercise(&mut audit);
    audit.check(&[K::Legend]);
}

#[test]
fn akh_search_window_forks() {
    let mut audit = Audit::default();
    akh_search::exercise(&mut audit);
    audit.check(&[K::EffectSearch]);
}

#[test]
fn dgm_overload_and_spell_names() {
    let mut audit = Audit::default();
    dgm_casts::exercise(&mut audit);
    audit.check(&[K::Priority, K::EntryValue, K::PayCosts]);
}

#[test]
fn dgm_return_and_entry_copy() {
    let mut audit = Audit::default();
    dgm_copies::exercise(&mut audit);
    audit.check(&[
        K::Targets,
        K::AdditionalCost,
        K::PayCosts,
        K::EntryCopy,
        K::OrderTriggers,
    ]);
}

#[test]
fn dgm_delayed_mana() {
    let mut audit = Audit::default();
    dgm_events::exercise(&mut audit);
    audit.check(&[K::EffectMana]);
}

#[test]
fn dgm_draw_replacements() {
    let mut audit = Audit::default();
    dgm_draw::exercise(&mut audit);
    audit.check(&[K::MiracleReveal]);
}

#[test]
fn dgm_fuse_casts() {
    let mut audit = Audit::default();
    dgm_fuse::exercise(&mut audit);
    audit.check(&[K::Priority, K::Targets, K::PayCosts, K::ResolutionCasts]);
}

#[test]
fn dgm_combat_graveyard_and_mill_costs() {
    let mut audit = Audit::default();
    dgm_graveyard::exercise(&mut audit);
    audit.check(&[
        K::CastCosts,
        K::ActivationCost,
        K::Targets,
        K::PayCosts,
        K::Attackers,
        K::Blockers,
        K::ResolutionMana,
    ]);
}

#[test]
fn dgm_linked_private_searches() {
    let mut audit = Audit::default();
    dgm_names::exercise(&mut audit);
    audit.check(&[K::EffectChoice, K::Targets]);
}

#[test]
fn dgm_delayed_groups() {
    let mut audit = Audit::default();
    dgm_turn::exercise(&mut audit);
    audit.check(&[K::EntryUnleash, K::Targets, K::Attackers, K::PayCosts]);
}

#[test]
fn dgm_random_announcement() {
    let mut audit = Audit::default();
    dgm_random::exercise(&mut audit);
    audit.check(&[K::Priority]);
}

#[test]
fn dgm_simultaneous_sacrifice() {
    let mut audit = Audit::default();
    dgm_sacrifice::exercise(&mut audit);
    audit.check(&[K::EffectChoice]);
}

#[test]
fn dgm_spell_exchanges_and_discards() {
    let mut audit = Audit::default();
    dgm_library::exercise(&mut audit);
    audit.check(&[K::ResolutionCasts, K::Targets, K::EffectDiscard]);
}

#[test]
fn dgm_cipher_and_entry_links() {
    let mut audit = Audit::default();
    dgm_links::exercise(&mut audit);
    audit.check(&[
        K::EffectChoice,
        K::ResolutionCasts,
        K::ResolutionMana,
        K::OrderTriggers,
        K::EffectOptional,
    ]);
}

#[test]
fn dgm_combat_requirements() {
    let mut audit = Audit::default();
    dgm_combat::exercise(&mut audit);
    audit.check(&[K::Targets, K::Attackers, K::Blockers]);
}

#[test]
fn hou_aftermath_forks() {
    let mut audit = Audit::default();
    hou_aftermath::exercise(&mut audit);
    audit.check(&[K::EffectDiscard, K::Priority, K::PayCosts]);
}

#[test]
fn hou_eternalize_forks() {
    let mut audit = Audit::default();
    hou_eternalize::exercise(&mut audit);
    audit.check(&[K::EffectChoice]);
}

#[test]
fn hou_search_forks() {
    let mut audit = Audit::default();
    hou_green::exercise(&mut audit);
    audit.check(&[K::EffectSearch, K::EffectChoice, K::EffectLibrarySelection]);
}

#[test]
fn hou_white_replacement_forks() {
    let mut audit = Audit::default();
    hou_white::exercise(&mut audit);
    audit.check(&[K::Replacement]);
}

mod ori_storage_mana;

#[test]
fn ori_storage_mana_forks() {
    let mut audit = Audit::default();
    ori_storage_mana::exercise(&mut audit);
    audit.check(&[K::SourceCounterAmount, K::PayCosts]);
}

mod frf_blocks;
#[test]
fn frf_blocks_forks() {
    let mut audit = Audit::default();
    frf_blocks::exercise(&mut audit);
    audit.check(&[K::Blockers, K::BlockPayment]);
}

mod frf_storage;
#[test]
fn frf_storage_forks() {
    let mut audit = Audit::default();
    frf_storage::exercise(&mut audit);
    audit.check(&[K::SourceCounterAmount, K::EffectMana, K::PayCosts]);
}

mod frf_manifest;
mod frf_spell_return;

mod frf_channel_harm;
#[test]
fn frf_channel_harm_forks() {
    let mut audit = Audit::default();
    frf_channel_harm::exercise(&mut audit);
    audit.check(&[K::Replacement]);
}

mod frf_delve;
#[test]
fn frf_delve_forks() {
    let mut audit = Audit::default();
    frf_delve::exercise(&mut audit);
    audit.check(&[K::CastCosts]);
}

mod frf_green_gold;
#[test]
fn frf_green_gold_forks() {
    let mut audit = Audit::default();
    frf_green_gold::exercise(&mut audit);
    audit.check(&[K::EffectChoice]);
}

mod frf_sacrifice;
#[test]
fn frf_sacrifice_forks() {
    let mut audit = Audit::default();
    frf_sacrifice::exercise(&mut audit);
    audit.check(&[K::EffectChoice]);
}

mod dtk_bolster;
mod dtk_dash;
mod dtk_departed_source_library;
mod dtk_entry_link;
mod dtk_morph;
mod dtk_turn_up_observers;

#[test]
fn dtk_bolster_replay() {
    let mut audit = Audit::default();
    dtk_bolster::exercise(&mut audit);
    audit.check(&[K::EffectChoice]);
}

#[test]
fn dtk_dash_replay() {
    let mut audit = Audit::default();
    dtk_dash::exercise(&mut audit);
    audit.check(&[K::PayCosts, K::OrderTriggers]);
}

#[test]
fn dtk_morph_replay() {
    let mut audit = Audit::default();
    dtk_morph::exercise(&mut audit);
    audit.check(&[K::FaceUpPayment]);
}

#[test]
fn dtk_entry_link_replay() {
    let mut audit = Audit::default();
    dtk_entry_link::exercise(&mut audit);
    audit.check(&[K::EntryExile, K::EffectChoice, K::ResolutionCasts]);
}

#[test]
fn dtk_turn_up_observers_replay() {
    let mut audit = Audit::default();
    dtk_turn_up_observers::exercise(&mut audit);
    audit.check(&[K::EffectChoice]);
}

#[test]
fn dtk_departed_source_library_replay() {
    let mut audit = Audit::default();
    dtk_departed_source_library::exercise(&mut audit);
    audit.check(&[K::EffectOptional, K::TargetLibrary]);
}

#[test]
fn xln_green_gold_forks() {
    let mut audit = Audit::default();
    xln_green_gold::exercise(&mut audit);
    audit.check(&[K::SourceCounterAmount, K::Targets, K::TargetAmount]);
}

#[test]
fn xln_artifact_combat_forks() {
    let mut audit = Audit::default();
    xln_artifact_combat::exercise(&mut audit);
    audit.check(&[K::Attackers]);
}

#[test]
fn xln_white_blue_forks() {
    let mut audit = Audit::default();
    xln_white_blue::exercise(&mut audit);
    audit.check(&[K::Targets, K::EffectOptional]);
}

#[test]
fn akh_combat_exert_forks() {
    let mut audit = Audit::default();
    akh_combat::exercise(&mut audit);
    audit.check(&[K::AttackExert, K::AttackPayment]);
}

#[test]
fn akh_choice_rules_forks() {
    let mut audit = Audit::default();
    akh_choices::exercise(&mut audit);
    audit.check(&[
        K::CardName,
        K::EffectChoice,
        K::EffectLibrarySelection,
        K::ResolutionCasts,
    ]);
}

#[test]
fn akh_counter_limited_cast_forks() {
    let mut audit = Audit::default();
    akh_counter_limited_cast::exercise(&mut audit);
    audit.check(&[K::Priority, K::PayCosts]);
}

#[test]
fn akh_opponent_choice_forks() {
    let mut audit = Audit::default();
    akh_opponent_choices::exercise(&mut audit);
    audit.check(&[K::EffectChoice, K::HandCardChoice]);
}

#[test]
fn aer_counter_receipts_forks() {
    let mut audit = Audit::default();
    aer_counter_receipts::exercise(&mut audit);
    audit.check(&[K::Replacement]);
}

#[test]
fn aer_crew_forks() {
    let mut audit = Audit::default();
    aer_crew::exercise(&mut audit);
    audit.check(&[K::Crew]);
}

#[test]
fn aer_energy_forks() {
    let mut audit = Audit::default();
    aer_energy::exercise(&mut audit);
    audit.check(&[K::EffectOptional]);
}

#[test]
fn aer_crew_mana_forks() {
    let mut audit = Audit::default();
    aer_crew::exercise_mana(&mut audit);
    audit.check(&[K::Crew, K::PayCosts]);
}

#[test]
fn aer_exact_source_and_counter_amount_forks() {
    let mut audit = Audit::default();
    aer_green_effects::exercise(&mut audit);
    audit.check(&[K::EffectChoice, K::SourceCounterAmount]);
}

#[test]
fn kld_named_search_forks() {
    let mut audit = Audit::default();
    kld_outcomes::exercise(&mut audit);
    audit.check(&[K::CardName, K::EffectChoice]);
}

#[test]
fn kld_public_top_spell_forks() {
    let mut audit = Audit::default();
    kld_rashmi::exercise(&mut audit);
    audit.check(&[K::ResolutionCasts]);
}

#[test]
fn ktk_exile_cast_forks() {
    let mut audit = Audit::default();
    ktk_exile::exercise(&mut audit);
    audit.check(&[
        K::Priority,
        K::X,
        K::Targets,
        K::PayCosts,
        K::ResolutionCasts,
    ]);
}

#[test]
fn kld_chosen_exiled_creature_forks() {
    let mut audit = Audit::default();
    kld_dubious::exercise(&mut audit);
    audit.check(&[K::EffectLibrarySelection, K::EffectChoice]);
}

#[test]
fn ktk_activated_quantity_costs() {
    let mut audit = Audit::default();
    ktk_activation::exercise(&mut audit);
    audit.check(&[
        K::X,
        K::Targets,
        K::PayCosts,
        K::CastCosts,
        K::AdditionalCost,
    ]);
}

mod ogw_discard;

#[test]
fn ogw_discard_replay() {
    let mut audit = Audit::default();
    ogw_discard::exercise(&mut audit);
    audit.check(&[K::X, K::Targets, K::AdditionalCost]);
}

mod ogw_death;

#[test]
fn ogw_death_replay() {
    let mut audit = Audit::default();
    ogw_death::exercise(&mut audit);
    audit.check(&[K::ZoneReplacement, K::Replacement]);
}
mod ogw_library;

mod ogw_name;

#[test]
fn ogw_name_replay() {
    let mut audit = Audit::default();
    ogw_name::exercise(&mut audit);
    audit.check(&[K::EffectSearch, K::EffectOptional]);
}

#[test]
fn ori_private_land_deployment_forks() {
    let mut audit = Audit::default();
    hands::exercise_land_deployment(&mut audit);
    audit.check(&[K::HandCardChoice]);
}

mod m15_placement;

#[test]
fn m15_attacker_placement_replay() {
    let mut audit = Audit::default();
    m15_placement::exercise(&mut audit);
    audit.check(&[K::TargetLibrary]);
}

#[test]
fn bng_cost_and_pile_choices() {
    let mut audit = Audit::default();
    bng_choice::exercise(&mut audit);
    audit.check(&[K::X, K::Targets, K::AdditionalCost, K::LinkedChoice]);
}

#[test]
fn bng_exchanged_spell_targets() {
    let mut audit = Audit::default();
    bng_combat::exercise(&mut audit);
    audit.check(&[
        K::EffectOptional,
        K::Retarget,
        K::AttackPayment,
        K::AttackExert,
        K::Enlist,
    ]);
}
