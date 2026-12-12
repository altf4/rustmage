//! Small dungeon graphs isolate CR 309/701.49 timing from the AFR room effects.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const FORK: Card = Card::Island;
const ONE_ROOM: Card = Card::Mountain;

const fn room(targets: TargetPlan, program: &'static [Instruction]) -> TriggeredAbility {
    TriggeredAbility {
        condition: TriggerCondition::DungeonRoom,
        targets,
        program,
    }
}

const FORK_RULES: CardRules = CardRules {
    extras: &CardExtras {
        dungeon_rooms: &[
            DungeonRoom {
                name: "Entry",
                exits: &[1, 2],
            },
            DungeonRoom {
                name: "Well",
                exits: &[],
            },
            DungeonRoom {
                name: "Shrine",
                exits: &[],
            },
        ],
        ..CardExtras::EMPTY
    },
    triggers: &[
        room(
            TargetPlan::NONE,
            &[Instruction::GainLife(PlayerSet::Controller, 1)],
        ),
        room(
            TargetPlan::NONE,
            &[Instruction::Draw(PlayerSet::Controller, 1)],
        ),
        room(
            TargetPlan::NONE,
            &[Instruction::GainLife(PlayerSet::Controller, 2)],
        ),
    ],
    ..CardRules::EMPTY
};
const SINGLE_RULES: CardRules = CardRules {
    extras: &CardExtras {
        dungeon_rooms: &[DungeonRoom {
            name: "Door",
            exits: &[],
        }],
        ..CardExtras::EMPTY
    },
    triggers: &[room(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[Instruction::Tap],
    )],
    ..CardRules::EMPTY
};
const SOURCES: &[Card] = &[FORK, ONE_ROOM];
const VENTURE: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        exhaust: false,
        cost: ActivationCost::ZERO,
        sorcery: false,
        once_per_turn: false,
        targets: TargetPlan::NONE,
        program: &[Instruction::VentureIntoDungeon(SOURCES)],
    }],
    ..CardRules::EMPTY
};
const DOUBLER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AdditionalOwnedDungeonRoomTrigger],
    }],
    ..CardRules::EMPTY
};
const LIMIT: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentsVentureOncePerTurn],
    }],
    ..CardRules::EMPTY
};
const WATCHER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DungeonCompleted,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 4)],
    }],
    ..CardRules::EMPTY
};
const DUNGEON_RULES: &[(Card, &CardRules)] = &[
    (FORK, &FORK_RULES),
    (ONE_ROOM, &SINGLE_RULES),
    (Card::GrizzlyBears, &VENTURE),
    (Card::Plains, &DOUBLER),
    (Card::Swamp, &LIMIT),
    (Card::GoblinPiker, &WATCHER),
];

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}
fn venture(game: &mut Game, source: CardId) {
    choose(
        game,
        |action| matches!(action, Action::Activate { card, ability: 0, .. } if *card == source),
    );
    pass_pair(game);
}
fn stack_waiting_triggers(game: &mut Game) {
    for _ in 0..12 {
        if game.state.pending == Pending::Priority {
            return;
        }
        choose(game, |action| matches!(action, Action::PutTrigger { .. }));
    }
    panic!("fixture trigger announcement exceeded bound")
}
fn history(game: &Game, player: Player) -> DungeonPlayerView {
    game.observe(player).dungeons.unwrap()[player.index()].clone()
}

#[test]
fn venture_choices_branch_with_owned_room_and_source_after_parent_disposal() {
    let _rules = fixture_rules::activate(DUNGEON_RULES);
    let p = Player::P1;
    let mut root = scenario(p);
    let source = spawn(&mut root, p, Card::GrizzlyBears, Zone::Battlefield);
    venture(&mut root, source);
    assert_eq!(
        root.observe(p).dungeon_choice,
        Some(DungeonChoiceView::Dungeon { choices: SOURCES })
    );
    assert!(root.observe(p.other()).dungeon_choice.is_none());
    reject(
        &mut root,
        Action::ChooseDungeon {
            dungeon: Card::Forest,
        },
    );
    reject(&mut root, Action::ChooseDungeonRoom { room: 1 });
    let checkpoint = root.snapshot();
    let mut raw = root.clone();
    let mut indexed = root.clone();
    let mut other = root.clone();
    let enter = Action::ChooseDungeon { dungeon: FORK };
    let at = root
        .legal_actions()
        .iter()
        .position(|a| *a == enter)
        .unwrap();
    drop(root);
    act(&mut raw, enter);
    indexed.apply_index(p, indexed.revision(), at).unwrap();
    assert_eq!(raw.snapshot(), indexed.snapshot());
    let entry = history(&raw, p).current.unwrap();
    assert_eq!(
        (entry.dungeon, entry.room, entry.room_name),
        (FORK, 0, "Entry")
    );
    assert_eq!(raw.object_view(entry.object.card).zone, Zone::Command);
    assert_eq!(raw.observe(p).dungeons, raw.observe(p.other()).dungeons);
    pass_pair(&mut raw);
    assert_eq!(raw.state.players[p.index()].life, 21);
    venture(&mut raw, source);
    assert_eq!(
        raw.observe(p).dungeon_choice,
        Some(DungeonChoiceView::Room {
            choices: vec![(1, "Well"), (2, "Shrine")]
        })
    );
    reject(&mut raw, Action::ChooseDungeonRoom { room: 0 });
    let fork = raw.snapshot();
    let mut well = raw.clone();
    act(&mut well, Action::ChooseDungeonRoom { room: 1 });
    let hand = well.state.players[p.index()].cards_drawn_this_turn;
    pass_pair(&mut well);
    assert_eq!(
        well.state.players[p.index()].cards_drawn_this_turn,
        hand + 1
    );
    assert_eq!(history(&well, p).completed, vec![(FORK, 1)]);
    well.restore(&fork).unwrap();
    act(&mut well, Action::ChooseDungeonRoom { room: 2 });
    pass_pair(&mut well);
    assert_eq!(well.state.players[p.index()].life, 23);
    assert_eq!(history(&well, p).completed, vec![(FORK, 1)]);
    other.restore(&checkpoint).unwrap();
    act(&mut other, Action::ChooseDungeon { dungeon: ONE_ROOM });
    act(
        &mut other,
        Action::ChooseTarget {
            target: Target::Card(source),
        },
    );
    assert_eq!(history(&other, p).current.unwrap().dungeon, ONE_ROOM);
    other.move_object(source, Zone::Graveyard);
    pass_pair(&mut other);
    assert_eq!(history(&other, p).completed, vec![(ONE_ROOM, 1)]);
    assert_eq!(history(&well, p.other()).completed, vec![]);
}

#[test]
fn bottom_room_waits_for_earlier_and_extra_triggers_but_another_venture_completes_it_now() {
    let _rules = fixture_rules::activate(DUNGEON_RULES);
    let p = Player::P0;
    let mut game = scenario(p);
    let source = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    spawn(&mut game, p, Card::Plains, Zone::Battlefield);
    spawn(&mut game, p, Card::GoblinPiker, Zone::Battlefield);
    venture(&mut game, source);
    act(&mut game, Action::ChooseDungeon { dungeon: FORK });
    stack_waiting_triggers(&mut game);
    assert_eq!(game.state.stack.len(), 2);
    let original = history(&game, p).current.unwrap().object;
    venture(&mut game, source);
    act(&mut game, Action::ChooseDungeonRoom { room: 2 });
    stack_waiting_triggers(&mut game);
    assert_eq!(game.state.stack.len(), 4);
    pass_pair(&mut game);
    pass_pair(&mut game);
    // The two final room abilities resolved, but the two opening room
    // abilities are still on the stack from this same dungeon.
    assert_eq!(game.state.players[p.index()].life, 24);
    assert!(history(&game, p).completed.is_empty());
    let mut forced = game.clone();
    venture(&mut forced, source);
    assert_eq!(history(&forced, p).completed, vec![(FORK, 1)]);
    act(&mut forced, Action::ChooseDungeon { dungeon: FORK });
    stack_waiting_triggers(&mut forced);
    let fresh = history(&forced, p).current.unwrap();
    assert_ne!(fresh.object, original);
    assert_eq!(fresh.room, 0);
    while !forced.state.stack.is_empty() {
        pass_pair(&mut forced);
    }
    assert_eq!(forced.state.players[p.index()].life, 32);
    assert_eq!(history(&forced, p).current.unwrap(), fresh);
    pass_pair(&mut game);
    assert!(history(&game, p).completed.is_empty());
    pass_pair(&mut game);
    assert_eq!(history(&game, p).completed, vec![(FORK, 1)]);
    assert!(history(&game, p).current.is_none());
    assert_eq!(game.state.stack.len(), 1);
    pass_pair(&mut game);
    assert_eq!(game.state.players[p.index()].life, 30);
}

#[test]
fn late_venture_restriction_counts_actual_ventures_per_player_per_turn() {
    let _rules = fixture_rules::activate(DUNGEON_RULES);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = spawn(&mut g, p, Card::GrizzlyBears, Zone::Battlefield);
    let enemy = spawn(&mut g, p.other(), Card::GrizzlyBears, Zone::Battlefield);
    venture(&mut g, source);
    act(&mut g, Action::ChooseDungeon { dungeon: FORK });
    pass_pair(&mut g);
    spawn(&mut g, p.other(), Card::Swamp, Zone::Battlefield);
    venture(&mut g, source);
    assert_eq!(g.state.pending, Pending::Priority);
    assert!(g.state.stack.is_empty());
    assert_eq!(history(&g, p).current.unwrap().room, 0);
    act(&mut g, Action::Pass);
    venture(&mut g, enemy);
    act(&mut g, Action::ChooseDungeon { dungeon: ONE_ROOM });
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(source),
        },
    );
    pass_pair(&mut g);
    assert!(g.object_view(source).tapped);
    assert_eq!(history(&g, p.other()).completed, vec![(ONE_ROOM, 1)]);
    g.finish_cleanup();
    // Even on the opponent's turn this is the first venture in its new turn.
    if g.actor() != Some(p) {
        act(&mut g, Action::Pass);
    }
    venture(&mut g, source);
    act(&mut g, Action::ChooseDungeonRoom { room: 2 });
    pass_pair(&mut g);
    assert_eq!(history(&g, p).completed, vec![(FORK, 1)]);
}
