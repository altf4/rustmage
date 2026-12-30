use crate::support::*;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::CreatureCardsEnterAnyGraveyard,
            targets: TargetPlan::NONE,
            program: &[Instruction::gain_life(10)],
        },
        TriggeredAbility {
            condition: TriggerCondition::LandCardEntersYourGraveyard,
            targets: TargetPlan::NONE,
            program: &[Instruction::gain_life(1)],
        },
    ],
    ..CardRules::EMPTY
};
const MILL: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::mill(PlayerSet::Each, 3)]),
    ..CardRules::EMPTY
};

#[test]
fn two_owners_in_one_creature_batch_and_each_land_in_your_own_graveyard() {
    let _r = fixture_rules::activate(&[(Card::GrizzlyBears, &OBSERVER), (Card::Shock, &MILL)]);
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    for owner in [p, p.other()] {
        put(&mut g, owner, "Bear Cub", Zone::Library);
        put(&mut g, owner, "Island", Zone::Library);
        put(&mut g, owner, "Forest", Zone::Library);
    }
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    let before = g.state.players[p.index()].life;
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    assert_eq!(g.state.stack.len(), 3);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, before + 12);
}

const WARD: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::GraveyardCardsCannotBeTargeted],
    }],
    ..CardRules::EMPTY
};
const RECOVER: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::graveyard(1, TargetRelation::Any)),
        &[Instruction::RETURN_TO_HAND],
    ),
    ..CardRules::EMPTY
};

#[test]
fn graveyard_protection_checks_both_players_at_cast_and_resolution() {
    let _r = fixture_rules::activate(&[(Card::GrizzlyBears, &WARD), (Card::Shock, &RECOVER)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let ward = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    let mine = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    let theirs = put(&mut g, p.other(), "Bear Cub", Zone::Graveyard);
    reject(&mut g, Action::AnnounceCast { card: spell });
    g.move_object(ward, Zone::Hand);
    for target in [mine, theirs] {
        let mut branch = g.clone();
        cast(&mut branch, spell, Some(Target::Card(target)));
        branch.move_object(ward, Zone::Battlefield);
        settle(&mut branch);
        assert_eq!(branch.object_view(target).zone, Zone::Graveyard);
    }
    cast(&mut g, spell, Some(Target::Card(mine)));
    settle(&mut g);
    assert_eq!(g.object_view(mine).zone, Zone::Hand);
}

const DELAYED: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ScheduleTurnTrigger {
            event: TurnCallbackEvent::ControlledPermanentEntry(1 | 32),
            ability: 0,
            once: false,
        }],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DelayedTargetEvent,
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(1)],
    }],
    ..CardRules::EMPTY
};
#[test]
fn delayed_entry_observer_checks_controller_and_counts_an_enchantment_creature_once() {
    let _r = fixture_rules::activate(&[(Card::Shock, &DELAYED)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, spell, None);
    settle(&mut g);
    g.move_object(spell, Zone::Exile);
    let life = g.state.players[p.index()].life;
    for (owner, name, expected) in [
        (p.other(), "Bear Cub", 0),
        (p, "Swiftfoot Boots", 0),
        (p, "Bear Cub", 1),
        (p, "Fang of Shigeki", 2),
        (p, "Roaring Earth", 3),
    ] {
        let id = put(&mut g, owner, name, Zone::Hand);
        g.move_object(id, Zone::Battlefield);
        g.prepare_triggers();
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].life, life + expected, "{name}");
    }
}

const OBSERVE_FIRST_LAND_BATCH: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::FirstLandCardsEnterYourGraveyard,
        &[Instruction::gain_life(1)],
    )],
    ..CardRules::EMPTY
};
const MILL_BOTH_FOR_LAND_HISTORY: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::mill(PlayerSet::Each, 2)]),
    ..CardRules::EMPTY
};
const END_TURN_FOR_LAND_HISTORY: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::EndTurn]),
    ..CardRules::EMPTY
};

#[test]
fn first_land_graveyard_batch_is_per_owner_survives_late_entry_and_resets() {
    let player = Player::P0;
    let watcher = "Colossal Majesty";
    let _fixture = fixture_rules::activate(&[
        (Card::from_name(watcher).unwrap(), &OBSERVE_FIRST_LAND_BATCH),
        (Card::from_name("Opt").unwrap(), &MILL_BOTH_FOR_LAND_HISTORY),
        (
            Card::from_name("Unsummon").unwrap(),
            &END_TURN_FOR_LAND_HISTORY,
        ),
    ]);
    let mut game = scenario(player);
    put(&mut game, player.other(), watcher, Zone::Battlefield);
    let opponent_library = &game.state.players[player.other().index()].library;
    let milled: Vec<_> = opponent_library.iter().rev().take(2).copied().collect();
    let first = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, first, None);
    act(&mut game, Action::Pass);
    let before_arrivals = game.snapshot();
    let actor = game.actor().unwrap();
    let revision = game.revision();
    let pass = game
        .legal_actions()
        .iter()
        .position(|action| *action == Action::Pass)
        .unwrap();
    let mut branch = game.clone();
    branch.apply_index(actor, revision, pass).unwrap();
    act(&mut game, Action::Pass);
    assert_eq!(game.snapshot(), branch.snapshot());
    assert_eq!(game.state.stack.len(), 1);
    let event = game.state.stack[0].event_object.as_ref().unwrap();
    assert!(
        milled
            .iter()
            .all(|&id| event.refers_to_object(game.object_ref(id)))
    );
    assert_eq!(event.semantic_objects.as_ref().unwrap().len(), 1);
    game.restore(&before_arrivals).unwrap();
    assert_eq!(game.land_cards_entered_graveyard_this_turn(), [false; 2]);
    act(&mut game, Action::Pass);
    assert_eq!(game.snapshot(), branch.snapshot());
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 20);
    assert_eq!(game.state.players[player.other().index()].life, 21);
    assert_eq!(game.land_cards_entered_graveyard_this_turn(), [true; 2]);

    let late = put(&mut game, player, watcher, Zone::Hand);
    cast(&mut game, late, None);
    settle(&mut game);
    let second = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, second, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 20);
    assert_eq!(game.state.players[player.other().index()].life, 21);

    let end = put(&mut game, player, "Unsummon", Zone::Hand);
    cast(&mut game, end, None);
    settle(&mut game);
    assert_eq!(game.state.active, player.other());
    assert_eq!(game.land_cards_entered_graveyard_this_turn(), [false; 2]);
    game.state.players[player.other().index()].mana = [0, 1, 0, 0, 0, 0];
    let third = put(&mut game, player.other(), "Opt", Zone::Hand);
    cast(&mut game, third, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 21);
    assert_eq!(game.state.players[player.other().index()].life, 22);
}

#[test]
fn replaced_land_arrival_leaves_the_first_actual_graveyard_batch_available() {
    let player = Player::P0;
    let watcher = "Colossal Majesty";
    let _fixture = fixture_rules::activate(&[
        (Card::from_name(watcher).unwrap(), &OBSERVE_FIRST_LAND_BATCH),
        (Card::from_name("Opt").unwrap(), &MILL_BOTH_FOR_LAND_HISTORY),
    ]);
    let mut game = scenario(player);
    put(&mut game, player, watcher, Zone::Battlefield);
    let replacement = put(
        &mut game,
        player.other(),
        "Leyline of the Void",
        Zone::Battlefield,
    );
    let first = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, first, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 20);

    let destroy = put(&mut game, player, "Disenchant", Zone::Hand);
    cast(&mut game, destroy, Some(Target::Card(replacement)));
    settle(&mut game);
    let second = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, second, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 21);
}

const ANIMATE_AND_BORROW_LAND: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::permanent(LAND_KIND, TargetRelation::Any)),
        &[
            Instruction::animate(
                Subject::Targets,
                &AnimationSpec {
                    base: Some((2, 2)),
                    ..AnimationSpec::UNTIL_END_OF_TURN
                },
            ),
            Instruction::GainControlUntilEndTurn,
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn first_land_graveyard_batch_uses_the_land_owner_even_when_death_is_suppressed() {
    let player = Player::P0;
    let owner = player.other();
    let watcher = "Colossal Majesty";
    let _fixture = fixture_rules::activate(&[
        (Card::from_name(watcher).unwrap(), &OBSERVE_FIRST_LAND_BATCH),
        (Card::from_name("Opt").unwrap(), &MILL_BOTH_FOR_LAND_HISTORY),
        (Card::Shock, &ANIMATE_AND_BORROW_LAND),
    ]);
    for suppress in [false, true] {
        let mut game = scenario(player);
        put(&mut game, player, watcher, Zone::Battlefield);
        put(&mut game, owner, watcher, Zone::Battlefield);
        let stopper = suppress.then(|| put(&mut game, owner, "Hushbringer", Zone::Battlefield));
        let land = put(&mut game, owner, "Forest", Zone::Battlefield);
        let borrow = put(&mut game, player, "Shock", Zone::Hand);
        cast(&mut game, borrow, Some(Target::Card(land)));
        settle(&mut game);
        assert_eq!(game.object_view(land).controller, player);
        assert!(game.object_view(land).is_creature());

        let destroy = put(&mut game, player, "Murder", Zone::Hand);
        cast(&mut game, destroy, Some(Target::Card(land)));
        settle(&mut game);
        let owner_life = if suppress { 20 } else { 21 };
        assert_eq!(game.object_view(land).zone, Zone::Graveyard);
        assert_eq!(game.state.players[player.index()].life, 20);
        assert_eq!(game.state.players[owner.index()].life, owner_life);
        assert_eq!(game.land_cards_entered_graveyard_this_turn(), [false, true]);

        if let Some(stopper) = stopper {
            let destroy = put(&mut game, player, "Murder", Zone::Hand);
            cast(&mut game, destroy, Some(Target::Card(stopper)));
            settle(&mut game);
        }
        let mill = put(&mut game, player, "Opt", Zone::Hand);
        cast(&mut game, mill, None);
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 21);
        assert_eq!(game.state.players[owner.index()].life, owner_life);
    }
}
