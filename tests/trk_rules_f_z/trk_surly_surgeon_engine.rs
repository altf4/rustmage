//! Surly Surgeon's live destruction replacement, including competing shields.
use crate::support::*;

use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::zone_replacements::ZoneReplacementKind, engine::*};

const SURGEON: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::SaveOtherPlusOneCreatureFromDestruction],
    }],
    ..CardRules::EMPTY
};
const DESTROY: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Creature), &[Instruction::Destroy]),
    ..CardRules::EMPTY
};
const REGENERATE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::Regenerate(Subject::Targets)],
    ),
    ..CardRules::EMPTY
};
const NO_REGENERATION: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::DestroyWithoutRegeneration],
    ),
    ..CardRules::EMPTY
};
const SACRIFICE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::creature_you_control()),
        &[Instruction::SacrificeTarget { group: 0 }],
    ),
    ..CardRules::EMPTY
};

fn rules() -> fixture_rules::Guard {
    fixture_rules::activate(&[
        (Card::GrizzlyBears, &SURGEON),
        (Card::from_name("Opt").unwrap(), &DESTROY),
        (Card::from_name("Shock").unwrap(), &REGENERATE),
        (Card::from_name("Unsummon").unwrap(), &NO_REGENERATION),
        (Card::from_name("Duress").unwrap(), &SACRIFICE),
    ])
}

fn destroy(game: &mut Game, by: Player, target: CardId) {
    cast_on(game, by, "Opt", target);
}

fn cast_on(game: &mut Game, by: Player, name: &str, target: CardId) {
    let spell = put(game, by, name, Zone::Hand);
    cast(game, spell, Some(Target::Card(target)));
    settle(game);
}

#[test]
fn effect_destruction_heals_exact_other_creature_and_ignores_sacrifice() {
    let _rules = rules();
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let surgeon = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let saved = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let opposing = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let mut counters = Counters::of(CounterKind::PlusOne, 2);
        counters.add(CounterKind::Stun, 1);
        game.set_counters(saved, counters);
        game.set_counters(opposing, Counters::of(CounterKind::PlusOne, 1));
        game.set_counters(surgeon, Counters::of(CounterKind::PlusOne, 1));
        game.state.objects[saved as usize].damage = 3;
        destroy(&mut game, player, saved);
        assert!(game.on_battlefield(saved));
        assert_eq!(game.counter_count(saved, CounterKind::PlusOne), 0);
        assert_eq!(game.counter_count(saved, CounterKind::Stun), 1);
        assert_eq!(game.state.objects[saved as usize].damage, 0);
        let next = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        game.set_counters(next, Counters::of(CounterKind::PlusOne, 1));
        let sacrifice = put(&mut game, player, "Duress", Zone::Hand);
        cast(&mut game, sacrifice, Some(Target::Card(next)));
        settle(&mut game);
        assert!(!game.on_battlefield(next));

        destroy(&mut game, player, surgeon);
        assert!(
            !game.on_battlefield(surgeon),
            "the source is not its own other creature"
        );
        destroy(&mut game, player, opposing);
        assert!(
            !game.on_battlefield(opposing),
            "opposing creature is not controlled"
        );
    }
}

#[test]
fn lethal_deathtouch_and_zero_toughness_have_distinct_state_based_outcomes() {
    let _rules = rules();
    let player = Player::P0;
    let mut game = scenario(player);
    let provider = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let lethal = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let mut lethal_counters = Counters::of(CounterKind::PlusOne, 1);
    lethal_counters.add(CounterKind::Shield, 1);
    game.set_counters(lethal, lethal_counters);
    game.state.objects[lethal as usize].damage = 3;
    act(&mut game, Action::Pass);
    assert!(game.on_battlefield(lethal));
    assert_eq!(game.counter_count(lethal, CounterKind::PlusOne), 0);
    assert_eq!(game.counter_count(lethal, CounterKind::Shield), 1);
    assert_eq!(game.state.objects[lethal as usize].damage, 0);

    let paired = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let mut simultaneous = Counters::of(CounterKind::PlusOne, 2);
    simultaneous.add(CounterKind::MinusOne, 1);
    game.set_counters(paired, simultaneous);
    game.state.objects[paired as usize].damage = 3;
    act(&mut game, Action::Pass);
    assert!(game.on_battlefield(paired));
    assert_eq!(game.counter_count(paired, CounterKind::PlusOne), 0);
    assert_eq!(game.counter_count(paired, CounterKind::MinusOne), 0);
    assert_eq!(game.state.objects[paired as usize].damage, 0);

    let deathtouch = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    game.set_counters(deathtouch, Counters::of(CounterKind::PlusOne, 1));
    game.state.objects[deathtouch as usize].deathtouch_since_sba = true;
    act(&mut game, Action::Pass);
    assert!(game.on_battlefield(deathtouch));
    assert_eq!(game.counter_count(deathtouch, CounterKind::PlusOne), 0);

    let zero = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    game.set_counters(zero, Counters::of(CounterKind::PlusOne, 1));
    game.state.objects[zero as usize].growth.toughness = -3;
    act(&mut game, Action::Pass);
    assert!(!game.on_battlefield(zero));
    assert!(game.on_battlefield(provider));
}

#[test]
fn shield_or_surgeon_choice_replays_exactly_on_raw_index_and_restore() {
    let _rules = rules();
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let target = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let mut counters = Counters::of(CounterKind::PlusOne, 2);
    counters.add(CounterKind::Shield, 1);
    game.set_counters(target, counters);
    game.state.objects[target as usize].damage = 2;
    let spell = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(target)));
    for _ in 0..8 {
        if game.state.pending != Pending::Priority {
            break;
        }
        act(&mut game, Action::Pass);
    }
    assert_eq!(game.state.pending, Pending::ZoneReplacement { player });
    let view = game.observe(player).zone_replacement_choice.unwrap();
    assert_eq!(view.from, Zone::Battlefield);
    assert_eq!(view.card, Some(Card::from_name("Bear Cub").unwrap()));
    assert!(
        game.observe(player.other())
            .zone_replacement_choice
            .is_none()
    );
    let shield = Action::ChooseZoneReplacement {
        effect: ZoneReplacementKind::DestructionShield,
    };
    let heal = Action::ChooseZoneReplacement {
        effect: ZoneReplacementKind::DestructionHeal,
    };
    let actions = game.legal_actions();
    assert!(actions.contains(&shield) && actions.contains(&heal));
    let index = actions.iter().position(|a| *a == heal).unwrap();
    let checkpoint = game.snapshot();
    let mut raw = game.clone();
    let mut indexed = game.clone();
    act(&mut raw, heal);
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    assert_eq!(raw.snapshot(), indexed.snapshot());
    assert_eq!(raw.counter_count(target, CounterKind::PlusOne), 0);
    assert_eq!(raw.counter_count(target, CounterKind::Shield), 1);
    assert_eq!(raw.state.objects[target as usize].damage, 0);
    indexed.restore(&checkpoint).unwrap();
    act(&mut indexed, shield);
    assert_eq!(indexed.counter_count(target, CounterKind::PlusOne), 2);
    assert_eq!(indexed.counter_count(target, CounterKind::Shield), 0);
    assert_eq!(indexed.state.objects[target as usize].damage, 2);
}

#[test]
fn copied_provider_control_and_ability_loss_are_live() {
    let _rules = rules();
    let player = Player::P0;
    let mut game = scenario(player);
    let copier = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let target = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let copy = game.object_ref(copier);
    game.set_copy_recipe(copy, CopyRecipe::new(Card::GrizzlyBears));
    let copied = game.snapshot();
    game.set_counters(target, Counters::of(CounterKind::PlusOne, 1));
    destroy(&mut game, player, target);
    assert!(game.on_battlefield(target));

    game.restore(&copied).unwrap();
    game.set_counters(target, Counters::of(CounterKind::PlusOne, 1));
    game.remove_abilities_exact(&[copy], copy, player, AnimationDuration::Permanent);
    destroy(&mut game, player, target);
    assert!(!game.on_battlefield(target));

    game.restore(&copied).unwrap();
    game.set_counters(target, Counters::of(CounterKind::PlusOne, 1));
    game.clear_copy_recipe(copy);
    destroy(&mut game, player, target);
    assert!(!game.on_battlefield(target));

    game.restore(&copied).unwrap();
    game.set_counters(target, Counters::of(CounterKind::PlusOne, 1));
    game.state.objects[copier as usize].controller = player.other();
    destroy(&mut game, player, target);
    assert!(!game.on_battlefield(target));
}

#[test]
fn a_shield_expires_at_cleanup_or_departure_and_cannot_save_non_destruction_deaths() {
    let _rules = rules();
    let player = Player::P0;
    let mut game = scenario(player);
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let exact = game.object_ref(bear);
    game.state.objects[bear as usize].damage = 1;
    cast_on(&mut game, player, "Shock", bear);
    assert_eq!(game.object_view(bear).damage, 1);
    assert!(!game.object_view(bear).tapped);
    assert_eq!(
        game.observe(player.other()).regeneration_shields[0].recipient,
        exact
    );

    let mut expired = game.clone();
    expired.begin_step(Step::Cleanup);
    expired.finish_cleanup();
    assert!(expired.observe(player).regeneration_shields.is_empty());
    let mut blinked = game.clone();
    blinked.move_object(bear, Zone::Exile);
    blinked.move_object(bear, Zone::Battlefield);
    assert_ne!(blinked.object_ref(bear), exact);
    assert!(blinked.observe(player).regeneration_shields.is_empty());
    destroy(&mut blinked, player, bear);
    assert_eq!(blinked.object_view(bear).zone, Zone::Graveyard);

    let mut zero = game.clone();
    zero.state.objects[bear as usize].growth.toughness = -2;
    act(&mut zero, Action::Pass);
    assert_eq!(zero.object_view(bear).zone, Zone::Graveyard);
    let mut sacrificed = game.clone();
    cast_on(&mut sacrificed, player, "Duress", bear);
    assert_eq!(sacrificed.object_view(bear).zone, Zone::Graveyard);
    let mut lethal = game.clone();
    lethal.state.objects[bear as usize].deathtouch_since_sba = true;
    act(&mut lethal, Action::Pass);
    assert_eq!(lethal.object_ref(bear), exact);
    assert!(lethal.object_view(bear).tapped);
    assert_eq!(lethal.object_view(bear).damage, 0);
    assert!(!lethal.state.objects[bear as usize].deathtouch_since_sba);
    destroy(&mut game, player, bear);
    assert_eq!(game.object_ref(bear), exact);
    assert!(game.object_view(bear).tapped);
    assert_eq!(game.object_view(bear).damage, 0);
    destroy(&mut game, player, bear);
    assert_eq!(game.object_view(bear).zone, Zone::Graveyard);
}

#[test]
fn destroy_without_regeneration_preserves_other_protections_and_unused_shields() {
    let _rules = rules();
    let player = Player::P0;
    let mut game = scenario(player);
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    cast_on(&mut game, player, "Shock", bear);
    let mut indestructible = game.clone();
    indestructible.state.objects[bear as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    cast_on(&mut indestructible, player, "Unsummon", bear);
    assert!(indestructible.on_battlefield(bear));
    assert_eq!(indestructible.observe(player).regeneration_shields.len(), 1);
    let mut surgeon = game.clone();
    put(&mut surgeon, player, "Grizzly Bears", Zone::Battlefield);
    surgeon.set_counters(bear, Counters::of(CounterKind::PlusOne, 1));
    cast_on(&mut surgeon, player, "Unsummon", bear);
    assert!(surgeon.on_battlefield(bear));
    assert_eq!(surgeon.counter_count(bear, CounterKind::PlusOne), 0);
    assert_eq!(surgeon.observe(player).regeneration_shields.len(), 1);
    game.set_counters(bear, Counters::of(CounterKind::Shield, 1));
    cast_on(&mut game, player, "Unsummon", bear);
    assert_eq!(game.counter_count(bear, CounterKind::Shield), 0);
    assert_eq!(game.observe(player).regeneration_shields.len(), 1);
    assert!(!game.object_view(bear).tapped);
    let mut ordinary = game.clone();
    destroy(&mut ordinary, player, bear);
    assert!(ordinary.object_view(bear).tapped);
    assert!(ordinary.observe(player).regeneration_shields.is_empty());
    cast_on(&mut game, player, "Unsummon", bear);
    assert_eq!(game.object_view(bear).zone, Zone::Graveyard);
    assert!(game.observe(player).regeneration_shields.is_empty());
}

#[test]
fn regeneration_removes_combatants_and_preserves_damage_history_for_lethal_hits() {
    let _rules = rules();
    let player = Player::P0;
    let mut game = scenario(player);
    let attacker = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let blocker = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    cast_on(&mut game, player, "Shock", attacker);
    cast_on(&mut game, player, "Shock", blocker);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Block { attacker, blocker });
    act(&mut game, Action::FinishBlockers);
    let mut early = game.clone();
    early.state.players[player.index()].mana = [8; 6];
    destroy(&mut early, player, blocker);
    assert!(early.state.attackers[0].blocked);
    assert!(early.state.blocks.is_empty() && early.state.blocking.is_empty());
    assert!(early.object_view(blocker).tapped);
    for _ in 0..8 {
        if game.state.step == Step::EndCombat {
            break;
        }
        act(&mut game, Action::Pass);
    }
    assert_eq!(game.state.step, Step::EndCombat);
    assert!(game.state.attackers.is_empty());
    assert!(game.state.blocks.is_empty() && game.state.blocking.is_empty());
    assert!(game.observe(player).regeneration_shields.is_empty());
    for id in [attacker, blocker] {
        let view = game.object_view(id);
        assert_eq!(view.zone, Zone::Battlefield);
        assert_eq!(view.damage, 0);
        assert!(view.tapped && view.damaged_this_turn);
    }
}

#[test]
fn affected_controller_chooses_between_exact_shields_and_replays_after_restore() {
    let _rules = rules();
    let player = Player::P0;
    let mut game = scenario(player);
    let bear = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    for _ in 0..2 {
        cast_on(&mut game, player, "Shock", bear);
    }
    let shields = game.observe(player).regeneration_shields;
    assert_ne!(shields[0].source, shields[1].source);
    let spell = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(bear)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let chooser = player.other();
    assert_eq!(
        game.state.pending,
        Pending::ZoneReplacement { player: chooser }
    );
    let choice = |n: usize| Action::ChooseZoneReplacement {
        effect: ZoneReplacementKind::Regeneration {
            source: shields[n].source,
            controller: player,
        },
    };
    let checkpoint = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == choice(1))
        .unwrap();
    let mut indexed = game.clone();
    act(&mut game, choice(1));
    indexed
        .apply_index(chooser, indexed.revision(), index)
        .unwrap();
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(game.observe(chooser).regeneration_shields, [shields[0]]);
    indexed.restore(&checkpoint).unwrap();
    act(&mut indexed, choice(0));
    assert_eq!(indexed.observe(player).regeneration_shields, [shields[1]]);
    destroy(&mut indexed, player, bear);
    assert!(indexed.on_battlefield(bear));
    assert!(indexed.observe(player).regeneration_shields.is_empty());
}
