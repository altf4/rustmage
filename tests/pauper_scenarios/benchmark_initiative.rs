//! CR 727. Separate the designation, its inherent triggers and the dungeon's
//! own room triggers. These fixtures need no particular physical source.
use crate::flows::{advance, apply_raw_and_index, start_step};
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

const FORK: CardRules = CardRules {
    effect: Effect::Dungeon,
    extras: &CardExtras {
        dungeon_rooms: &[
            DungeonRoom {
                name: "Entrance",
                exits: &[1, 2],
            },
            DungeonRoom {
                name: "Left",
                exits: &[],
            },
            DungeonRoom {
                name: "Right",
                exits: &[],
            },
        ],
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility::untargeted(TriggerCondition::DungeonRoom, &[Instruction::gain_life(1)]),
        TriggeredAbility::untargeted(TriggerCondition::DungeonRoom, &[Instruction::gain_life(2)]),
        TriggeredAbility::untargeted(TriggerCondition::DungeonRoom, &[Instruction::gain_life(3)]),
    ],
    ..CardRules::EMPTY
};
const TAKE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::TakeInitiative(&[Card::Mountain])],
    ),
    ..CardRules::EMPTY
};
const VENTURE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::VentureIntoDungeon(&[Card::Plains])],
    ),
    ..CardRules::EMPTY
};
const RULES: &[(Card, &CardRules)] = &[
    (Card::Mountain, &FORK),
    (Card::Plains, &FORK),
    (Card::Shock, &TAKE),
    (Card::LightningBolt, &VENTURE),
];

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn take(game: &mut Game, player: Player) {
    if game.actor() != Some(player) {
        act(game, Action::Pass);
    }
    let source = spawn(game, player, Card::Shock, Zone::Hand);
    cast(game, source, None);
    pass_pair(game);
    assert!(history(game, player).has_initiative);
    assert!(!history(game, player.other()).has_initiative);
    assert_eq!(
        game.observe(player).dungeons,
        game.observe(player.other()).dungeons
    );
    check_trigger(game, SourceLessRule::InitiativeTaken, player, player);
}

fn history(game: &Game, player: Player) -> DungeonPlayerView {
    game.observe(player).dungeons.unwrap()[player.index()].clone()
}

fn check_trigger(game: &Game, rule: SourceLessRule, controller: Player, affected_player: Player) {
    let trigger = game.state.stack.last().unwrap();
    assert!(trigger.source.is_none());
    assert_eq!(trigger.controller, controller);
    assert_eq!(
        trigger.kind,
        StackKind::InherentRule {
            rule,
            affected_player
        }
    );
}

#[test]
fn initiative_upkeep_retake_and_combat_use_independent_stack_triggers() {
    let _rules = fixture_rules::activate(RULES);
    let mut g = scenario(Q);
    assert!(g.observe(P).dungeons.is_none());
    take(&mut g, P);
    assert!(history(&g, P).current.is_none());

    // A countered venture doesn't reverse the change of designation.
    let mut denied = g.clone();
    let target = Target::Stack(denied.state.stack.last().unwrap().id);
    let counter = put(&mut denied, Q, "Disallow", Zone::Hand);
    cast(&mut denied, counter, Some(target));
    settle(&mut denied);
    assert!(history(&denied, P).has_initiative);
    assert!(history(&denied, P).current.is_none());

    settle(&mut g);
    assert_eq!(g.state.players[0].life, 21);
    assert_eq!(history(&g, P).current.unwrap().dungeon, Card::Mountain);
    let mut retake = g.clone();
    take(&mut retake, P);
    pass_pair(&mut retake);
    assert!(retake.observe(Q).dungeon_choice.is_none());
    reject(&mut retake, Action::ChooseDungeonRoom { room: 0 });
    apply_raw_and_index(&mut retake, Action::ChooseDungeonRoom { room: 2 });
    settle(&mut retake);
    assert_eq!(retake.state.players[0].life, 24);
    assert_eq!(history(&retake, P).completed, vec![(Card::Mountain, 1)]);
    assert!(history(&retake, P).has_initiative);

    // Resolve an upkeep trigger even after another player takes the initiative.
    let mut upkeep = g.clone();
    start_step(&mut upkeep, Step::Upkeep);
    assert!(upkeep.state.stack.is_empty());
    advance(&mut upkeep, |g| g.state.pending == Pending::Attackers);
    act(&mut upkeep, Action::FinishAttackers);
    advance(&mut upkeep, |g| {
        g.state.active == P && g.state.step == Step::Upkeep
    });
    check_trigger(&upkeep, SourceLessRule::InitiativeUpkeep, P, P);
    upkeep.state.players[1].mana = [0, 0, 0, 1, 0, 0];
    take(&mut upkeep, Q);
    pass_pair(&mut upkeep); // Q's venture
    pass_pair(&mut upkeep); // Q's room
    pass_pair(&mut upkeep); // P's venture
    apply_raw_and_index(&mut upkeep, Action::ChooseDungeonRoom { room: 1 });
    settle(&mut upkeep);
    assert_eq!(history(&upkeep, P).completed, vec![(Card::Mountain, 1)]);
    assert!(history(&upkeep, Q).has_initiative);

    let burn = put(&mut g, Q, "Lightning Strike", Zone::Hand);
    cast(&mut g, burn, Some(Target::Player(P)));
    pass_pair(&mut g);
    assert!(g.state.stack.is_empty());
    let one = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    let two = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    for card in [one, two] {
        act(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| g.state.step == Step::CombatDamage);
    assert_eq!(g.state.players[0].life, 14);
    assert_eq!(g.state.stack.len(), 1);
    check_trigger(&g, SourceLessRule::InitiativeCombatDamage, P, Q);
    assert!(history(&g, P).has_initiative);
    act(&mut g, Action::Pass);
    apply_raw_and_index(&mut g, Action::Pass);
    assert!(history(&g, Q).has_initiative);
    assert!(history(&g, Q).current.is_none());
    check_trigger(&g, SourceLessRule::InitiativeTaken, Q, Q);
    settle(&mut g);
    for player in [P, Q] {
        assert_eq!(history(&g, player).current.unwrap().room, 0);
    }
    assert_ne!(history(&g, P).current, history(&g, Q).current);
}

#[test]
fn initiative_continues_an_existing_dungeon_and_ordinary_venture_continues_undercity() {
    let _rules = fixture_rules::activate(RULES);
    for first in [Card::Mountain, Card::Plains] {
        let mut g = scenario(P);
        for dungeon in [
            first,
            if first == Card::Plains {
                Card::Mountain
            } else {
                Card::Plains
            },
        ] {
            if dungeon == Card::Mountain {
                take(&mut g, P);
            } else {
                let spell = spawn(&mut g, P, Card::LightningBolt, Zone::Hand);
                cast(&mut g, spell, None);
            }
            pass_pair(&mut g);
            if dungeon == first {
                settle(&mut g);
                assert_eq!(history(&g, P).current.unwrap().dungeon, first);
            } else {
                apply_raw_and_index(&mut g, Action::ChooseDungeonRoom { room: 1 });
            }
        }
        settle(&mut g);
        assert_eq!(history(&g, P).completed, vec![(first, 1)]);
        assert!(history(&g, P).has_initiative);
    }
}

const GOAD: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
        &[Instruction::GoadTargets],
    ),
    ..CardRules::EMPTY
};

#[test]
fn goad_requires_an_attack_and_prefers_other_players_only_when_possible() {
    let _rules = fixture_rules::activate(&[(Card::GiantGrowth, &GOAD)]);
    for goader in [P, Q] {
        let mut g = scenario(P);
        let card = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let walker = put(&mut g, Q, "Liliana, Dreadhorde General", Zone::Battlefield);
        g.add_counter(walker, CounterKind::Loyalty, 6);
        for _ in 0..2 {
            if goader == Q {
                act(&mut g, Action::Pass);
            }
            let spell = spawn(&mut g, goader, Card::GiantGrowth, Zone::Hand);
            cast(&mut g, spell, Some(Target::Card(card)));
            settle(&mut g);
        }
        assert_eq!(
            g.state.roles.as_ref().unwrap().source_linked_effects.len(),
            1
        );
        let mut blink = g.clone();
        blink.move_object(card, Zone::Exile);
        blink.move_object(card, Zone::Battlefield);
        blink.state.objects[card as usize].summoning_sick = false;
        advance(&mut blink, |g| g.state.pending == Pending::Attackers);
        act(&mut blink, Action::FinishAttackers);

        advance(&mut g, |g| g.state.pending == Pending::Attackers);
        reject(&mut g, Action::FinishAttackers);
        let walker_attack = Action::AttackPlaneswalker {
            card,
            defender: g.object_ref(walker),
        };
        if goader == P {
            reject(&mut g, walker_attack);
            apply_raw_and_index(&mut g, Action::Attack { card });
        } else {
            apply_raw_and_index(&mut g, walker_attack);
        }
        act(&mut g, Action::FinishAttackers);
        advance(&mut g, |g| {
            g.state.active == Q && g.state.step == Step::Upkeep
        });
        assert_eq!(g.attacks_each_combat(card), goader == P);
    }
}

#[test]
fn goad_checks_the_last_required_attacker_with_bounded_work_on_both_board_sizes() {
    const REQUIRE_ATTACK: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::RequireAnAttackAgainstControllerOrPlaneswalker],
        }],
        ..CardRules::EMPTY
    };
    let _rules =
        fixture_rules::activate(&[(Card::GiantGrowth, &GOAD), (Card::Plains, &REQUIRE_ATTACK)]);
    for attackers in [8, 80] {
        for providers in [1, 6] {
            let mut g = scenario(P);
            for _ in 0..providers {
                spawn(&mut g, Q, Card::Plains, Zone::Battlefield);
            }
            let army: Vec<_> = (0..attackers)
                .map(|_| put(&mut g, P, "Bear Cub", Zone::Battlefield))
                .collect();
            let required = &army[attackers - providers..];
            for &card in required {
                act(&mut g, Action::Pass);
                let spell = spawn(&mut g, Q, Card::GiantGrowth, Zone::Hand);
                cast(&mut g, spell, Some(Target::Card(card)));
                settle(&mut g);
            }
            advance(&mut g, |g| g.state.pending == Pending::Attackers);
            // A volunteer satisfies all defender requirements. Only the
            // individual goads can prevent the declaration from finishing.
            act(&mut g, Action::Attack { card: army[0] });
            let (&last, others) = required.split_last().unwrap();
            for &card in others {
                act(&mut g, Action::Attack { card });
            }
            let before = g.snapshot();
            Game::take_relation_reads();
            assert_eq!(
                g.apply(P, Action::FinishAttackers),
                Err(Error::IllegalAction)
            );
            let rows = Game::take_relation_reads();
            assert!(
                (providers..=3 * providers).contains(&rows),
                "{rows} provider probes for {providers} goads and {attackers} attackers"
            );
            assert_eq!(g.snapshot(), before);
            act(&mut g, Action::Attack { card: last });
            Game::limit_next_legality_check(512 * g.state.objects.len());
            g.apply(P, Action::FinishAttackers).unwrap();
        }
    }
}
