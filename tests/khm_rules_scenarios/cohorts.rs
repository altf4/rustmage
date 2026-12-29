use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const SACRIFICE_PAIR: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::sacrifice(
            PlayerSet::Each,
            SacrificeFilter::CREATURE,
            2,
        )],
    ),
    ..CardRules::EMPTY
};

const RANDOM_DEATH_DAMAGE: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::DamageRandomOpposingCreature(7)],
    }],
    ..CardRules::EMPTY
};

const DWARF_TAP_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledPermanentOfSubtypeBecomesTapped("Dwarf"),
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(1)],
    }],
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn fixed_sacrifices_collect_apnap_choices_and_then_move_every_selected_creature_together() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &SACRIFICE_PAIR)]);
    let active = Player::P1;
    let caster = active.other();
    let mut game = scenario(active);
    let active_creatures = std::array::from_fn::<_, 3, _>(|_| {
        put(&mut game, active, "Grizzly Bears", Zone::Battlefield)
    });
    let caster_creatures = std::array::from_fn::<_, 3, _>(|_| {
        put(&mut game, caster, "Grizzly Bears", Zone::Battlefield)
    });
    let spell = put(&mut game, caster, "Shock", Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(active));
    let choose_card = |game: &Game, card| Action::Sacrifice {
        object: game.object_ref(card),
    };
    let foreign = choose_card(&game, caster_creatures[0]);
    reject(&mut game, foreign);
    for card in active_creatures[..2].iter().copied() {
        let action = choose_card(&game, card);
        act(&mut game, action);
    }
    assert_eq!(game.actor(), Some(caster));
    assert_eq!(
        game.object_view(active_creatures[0]).zone,
        Zone::Battlefield
    );
    for card in caster_creatures[..2].iter().copied() {
        let action = choose_card(&game, card);
        act(&mut game, action);
    }
    settle(&mut game);
    for card in [
        active_creatures[0],
        active_creatures[1],
        caster_creatures[0],
        caster_creatures[1],
    ] {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
    assert_eq!(
        game.object_view(active_creatures[2]).zone,
        Zone::Battlefield
    );
    assert_eq!(
        game.object_view(caster_creatures[2]).zone,
        Zone::Battlefield
    );
}

#[test]
fn a_departed_source_deals_seeded_nontargeting_damage_to_one_current_opposing_creature() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &RANDOM_DEATH_DAMAGE)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let allies = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let victims = std::array::from_fn::<_, 2, _>(|_| {
        put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        )
    });
    for id in victims {
        game.add_counter(id, CounterKind::Hexproof, 1);
    }
    let lethal = put(&mut game, player, "Lightning Strike", Zone::Hand);
    cast(&mut game, lethal, Some(Target::Card(source)));
    pass_pair(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    assert!(game.state.stack.last().unwrap().targets.is_empty());
    let snapshot = game.snapshot();
    let mut replay = game.clone();
    settle(&mut game);
    replay.restore(&snapshot).unwrap();
    settle(&mut replay);
    assert_eq!(game.snapshot(), replay.snapshot());
    assert_eq!(game.object_view(allies).zone, Zone::Battlefield);
    assert_eq!(
        victims
            .into_iter()
            .filter(|&id| game.object_view(id).zone == Zone::Graveyard)
            .count(),
        1
    );
}

#[test]
fn a_subtype_tap_observer_emits_one_trigger_per_matching_permanent_in_a_batch() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &DWARF_TAP_OBSERVER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let dwarf = put(
        &mut game,
        player,
        "Magda, the Hoardmaster",
        Zone::Battlefield,
    );
    let changeling = put(&mut game, player, "Three Tree Mascot", Zone::Battlefield);
    let other_type = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let opposing = put(
        &mut game,
        player.other(),
        "Three Tree Mascot",
        Zone::Battlefield,
    );
    game.tap_objects(&[dwarf, changeling, other_type, opposing]);
    assert_eq!(game.state.pending_triggers.len(), 2);
    for _ in 0..8 {
        if game.state.players[player.index()].life == 22 {
            break;
        }
        choose(&mut game, |action| {
            matches!(action, Action::Pass | Action::PutTrigger { .. })
        });
    }
    assert_eq!(game.state.players[player.index()].life, 22);
    game.tap_objects(&[dwarf, changeling]);
    assert!(game.state.pending_triggers.is_empty());
}
