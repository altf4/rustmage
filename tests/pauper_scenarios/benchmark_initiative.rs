//! CR 727. Separate the designation, its inherent triggers and the dungeon's
//! own room triggers. These fixtures need no particular physical source.
use crate::flows::{
    TREASURE, advance, announce_activation, apply_raw_and_index, choose_targets, start_step, tokens,
};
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

const UNDERCITY: Card = Card::from_catalogue_id(18527);
const SKELETON: Card = Card::from_catalogue_id(18528);

fn cast_hunter(g: &mut Game) -> CardId {
    let hunter = put(g, P, "Avenging Hunter", Zone::Hand);
    g.state.players[0].mana = [0, 0, 0, 0, 1, 4];
    cast(g, hunter, None);
    pass_pair(g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert_eq!(stats(g, hunter), (5, 4));
    assert!(g.keywords(hunter).contains(Keywords::TRAMPLE));
    assert_eq!(g.state.stack.last().unwrap().source.unwrap().id, hunter);
    hunter
}

fn enter_secret_entrance(g: &mut Game) {
    pass_pair(g); // Avenging Hunter's entry trigger
    assert!(history(g, P).has_initiative);
    check_trigger(g, SourceLessRule::InitiativeTaken, P, P);
    pass_pair(g); // venture
    let entry = history(g, P).current.unwrap();
    assert_eq!(
        (entry.dungeon, entry.room_name),
        (UNDERCITY, "Secret Entrance")
    );
    assert_eq!(g.object_view(entry.object.card).zone, Zone::Command);
    assert!(entry.dungeon.has_subtype("Undercity"));
    pass_pair(g); // Secret Entrance
    assert!(g.observe(P).search_choice.is_some());
    assert!(g.observe(Q).search_choice.is_none());
}

fn open_door(g: &mut Game, door: CardId) {
    // Preserve the Treasure's tagged mana if Stash supplied the blue.
    let mana = &mut g.state.players[0].mana;
    if mana[1] == 0 {
        mana[1] = 1;
    }
    mana[5] += 4;
    announce_activation(g, door, 0);
    pay(g);
    pass_pair(g);
}

fn city() -> (Game, CardId, CardId) {
    let mut g = scenario(P);
    let door = put(&mut g, P, "Secret Door", Zone::Battlefield);
    let hunter = cast_hunter(&mut g);
    enter_secret_entrance(&mut g);
    apply_raw_and_index(&mut g, Action::FinishSearch);
    settle(&mut g);
    assert_eq!(g.hand_count(P), 0);
    (g, door, hunter)
}

fn visit(g: &mut Game, door: CardId, room: u16, name: &str) {
    open_door(g, door);
    if g.observe(P).dungeon_choice.is_some() {
        assert!(g.observe(Q).dungeon_choice.is_none());
        apply_raw_and_index(g, Action::ChooseDungeonRoom { room });
    }
    let current = history(g, P).current.unwrap();
    assert_eq!(
        (current.dungeon, current.room, current.room_name),
        (UNDERCITY, room, name)
    );
}

#[test]
fn avenging_hunter_takes_the_initiative_and_advances_undercity() {
    let mut g = scenario(P);
    let basic = put(&mut g, P, "Island", Zone::Library);
    let nonbasic = put(&mut g, P, "Evolving Wilds", Zone::Library);
    let hunter = cast_hunter(&mut g);
    assert!(g.object_view(hunter).has_subtype("Dragon"));
    assert!(g.object_view(hunter).has_subtype("Ranger"));
    assert!(g.observe(P).dungeons.is_none());
    let murder = put(&mut g, Q, "Murder", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, murder, Some(Target::Card(hunter)));
    pass_pair(&mut g);
    assert_eq!(g.object_view(hunter).zone, Zone::Graveyard);
    enter_secret_entrance(&mut g);
    reject(&mut g, Action::ChooseSearch { card: nonbasic });
    let rng = g.state.rng;
    apply_raw_and_index(&mut g, Action::ChooseSearch { card: basic });
    if g.legal_actions().contains(&Action::FinishSearch) {
        act(&mut g, Action::FinishSearch);
    }
    settle(&mut g);
    assert_ne!(g.state.rng, rng);
    assert_eq!(g.object_view(basic).zone, Zone::Hand);
    assert!(g.observe(Q).known_hand.contains(&g.object_ref(basic)));
    assert_eq!(g.object_view(nonbasic).zone, Zone::Library);

    let second = cast_hunter(&mut g);
    pass_pair(&mut g);
    pass_pair(&mut g);
    assert_eq!(
        g.observe(P).dungeon_choice,
        Some(DungeonChoiceView::Room {
            choices: vec![(1, "Forge"), (2, "Lost Well")]
        })
    );
    reject(&mut g, Action::ChooseDungeonRoom { room: 4 });
    apply_raw_and_index(&mut g, Action::ChooseDungeonRoom { room: 1 });
    choose_targets(&mut g, &[Target::Card(second)]);
    settle(&mut g);
    assert_eq!(stats(&g, second), (7, 6));

    // Ordinary venture cannot start Undercity. Conversely, the Hunter will
    // advance the marker in an ordinary dungeon instead of replacing it.
    let mut ordinary = scenario(P);
    let door = put(&mut ordinary, P, "Secret Door", Zone::Battlefield);
    open_door(&mut ordinary, door);
    reject(&mut ordinary, Action::ChooseDungeon { dungeon: UNDERCITY });
    let mine = Card::from_name("Lost Mine of Phandelver").unwrap();
    act(&mut ordinary, Action::ChooseDungeon { dungeon: mine });
    pass_pair(&mut ordinary);
    let card = ordinary.top_library_card(P).unwrap();
    act(
        &mut ordinary,
        Action::ArrangeLibrary {
            card,
            destination: LibraryDestination::Top,
        },
    );
    settle(&mut ordinary);
    cast_hunter(&mut ordinary);
    pass_pair(&mut ordinary);
    pass_pair(&mut ordinary);
    act(&mut ordinary, Action::ChooseDungeonRoom { room: 2 });
    settle(&mut ordinary);
    let current = history(&ordinary, P).current.unwrap();
    assert_eq!((current.dungeon, current.room_name), (mine, "Mine Tunnels"));
    assert_eq!(tokens(&ordinary, P, TREASURE).len(), 1);
}

fn pass_turn_without_attacking(g: &mut Game) {
    let next = g.state.active.other();
    advance(g, |g| g.state.pending == Pending::Attackers);
    act(g, Action::FinishAttackers);
    advance(g, |g| {
        g.state.active == next && g.state.step == Step::Upkeep
    });
}

#[test]
fn undercity_rooms_resolve_and_complete_in_order() {
    let (mut g, door, hunter) = city();
    visit(&mut g, door, 1, "Forge");
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    choose_targets(&mut g, &[Target::Card(hunter)]);
    assert_eq!(g.counter_count(hunter, CounterKind::PlusOne), 0);
    settle(&mut g);
    assert_eq!(g.counter_count(hunter, CounterKind::PlusOne), 2);

    let mut arena = g.clone();
    let opponent = put(&mut arena, Q, "Bear Cub", Zone::Battlefield);
    visit(&mut arena, door, 4, "Arena");
    choose_targets(&mut arena, &[Target::Card(opponent)]);
    settle(&mut arena);
    assert!(arena.attacks_each_combat(opponent));
    assert_eq!(arena.dungeon_exits(P), &[6, 7]);
    pass_turn_without_attacking(&mut arena);
    advance(&mut arena, |g| g.state.pending == Pending::Attackers);
    reject(&mut arena, Action::FinishAttackers);
    act(&mut arena, Action::Attack { card: opponent });
    act(&mut arena, Action::FinishAttackers);

    visit(&mut g, door, 3, "Trap!");
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(hunter),
        },
    );
    choose_targets(&mut g, &[Target::Player(Q)]);
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 15);
    let top = g.top_library_card(P).unwrap();
    visit(&mut g, door, 6, "Archives");
    settle(&mut g);
    assert_eq!(g.object_view(top).zone, Zone::Hand);

    // Entry observers must see the counters. The choice exposes exactly ten
    // cards, and neither declining nor reaching the eleventh card is legal.
    put(&mut g, P, "Garruk's Uprising", Zone::Battlefield);
    let below = put(&mut g, P, "Hill Giant", Zone::Library);
    for _ in 0..7 {
        put(&mut g, P, "Forest", Zone::Library);
    }
    let land = put(&mut g, P, "Island", Zone::Library);
    let other = put(&mut g, P, "Ornithopter", Zone::Library);
    let chosen = put(&mut g, P, "Grizzly Bears", Zone::Library);
    visit(&mut g, door, 8, "Throne of the Dead Three");
    assert!(history(&g, P).completed.is_empty());
    pass_pair(&mut g);
    for viewer in [P, Q] {
        let choice = g.observe(viewer).library_selection.unwrap();
        assert!(choice.public && choice.reveal);
        assert_eq!(choice.remaining.len(), 10);
        assert!(choice.remaining.iter().any(|o| o.id == other));
        assert!(!choice.remaining.iter().any(|o| o.id == below));
    }
    reject(&mut g, Action::FinishLibrarySelection);
    for card in [land, below] {
        reject(&mut g, Action::SelectLibrary { card });
    }
    let rng = g.state.rng;
    apply_raw_and_index(&mut g, Action::SelectLibrary { card: chosen });
    if g.legal_actions().contains(&Action::FinishLibrarySelection) {
        act(&mut g, Action::FinishLibrarySelection);
    }
    assert_ne!(g.state.rng, rng);
    assert!(g.on_battlefield(chosen));
    assert_eq!(g.object_view(other).zone, Zone::Library);
    assert_eq!(g.counter_count(chosen, CounterKind::PlusOne), 3);
    assert_eq!(stats(&g, chosen), (5, 5));
    assert!(g.keywords(chosen).contains(Keywords::HEXPROOF));
    assert!(!g.keywords(hunter).contains(Keywords::HEXPROOF));
    assert!(history(&g, P).current.is_none());
    assert_eq!(history(&g, P).completed, vec![(UNDERCITY, 1)]);
    settle(&mut g);
    assert_eq!(g.hand_count(P), 2); // Archives plus Garruk's Uprising
    pass_turn_without_attacking(&mut g);
    assert!(g.keywords(chosen).contains(Keywords::HEXPROOF));
    pass_turn_without_attacking(&mut g);
    assert!(!g.keywords(chosen).contains(Keywords::HEXPROOF));
    assert_eq!(g.counter_count(chosen, CounterKind::PlusOne), 3);
    check_trigger(&g, SourceLessRule::InitiativeUpkeep, P, P);
    pass_pair(&mut g);
    assert_eq!(history(&g, P).current.unwrap().room_name, "Secret Entrance");
}

#[test]
fn undercity_creates_treasure_and_menace_skeleton() {
    let (mut g, door, _) = city();
    let lower = put(&mut g, P, "Swamp", Zone::Library);
    let upper = put(&mut g, P, "Plains", Zone::Library);
    visit(&mut g, door, 2, "Lost Well");
    pass_pair(&mut g);
    assert_eq!(g.observe(P).library_choice.unwrap().remaining.len(), 2);
    assert!(g.observe(Q).library_choice.is_none());
    apply_raw_and_index(
        &mut g,
        Action::ArrangeLibrary {
            card: upper,
            destination: LibraryDestination::Bottom,
        },
    );
    act(
        &mut g,
        Action::ArrangeLibrary {
            card: lower,
            destination: LibraryDestination::Top,
        },
    );
    settle(&mut g);
    assert_eq!(g.top_library_card(P), Some(lower));
    assert_eq!(g.state.players[0].library.first(), Some(&upper));
    assert_eq!(g.dungeon_exits(P), &[4, 5]);
    visit(&mut g, door, 5, "Stash");
    settle(&mut g);
    let treasure = tokens(&g, P, TREASURE);
    assert_eq!(treasure.len(), 1);
    choose(
        &mut g,
        |a| matches!(a, Action::ActivateMana { card, production: [0,1,0,0,0,0], .. } if *card == treasure[0]),
    );
    assert!(!g.on_battlefield(treasure[0]));
    assert_eq!(g.state.players[0].mana.iter().sum::<u32>(), 1);
    visit(&mut g, door, 7, "Catacombs");
    assert_eq!(g.state.players[0].mana, [0; 6]);
    settle(&mut g);
    let skeletons = tokens(&g, P, SKELETON);
    assert_eq!(skeletons.len(), 1);
    let skeleton = skeletons[0];
    let view = g.object_view(skeleton);
    assert!(view.has_subtype("Skeleton"));
    assert_eq!(view.colors, 4);
    assert_eq!(stats(&g, skeleton), (4, 1));
    assert!(view.keywords.contains(Keywords::MENACE));

    visit(&mut g, door, 8, "Throne of the Dead Three");
    pass_pair(&mut g);
    let miss = g.observe(Q).library_selection.unwrap();
    assert_eq!(miss.remaining.len(), 10);
    let rng = g.state.rng;
    apply_raw_and_index(&mut g, Action::FinishLibrarySelection);
    settle(&mut g);
    assert_ne!(g.state.rng, rng);
    assert_eq!(history(&g, P).completed, vec![(UNDERCITY, 1)]);
    assert_eq!(g.state.players[0].library.len(), 10);

    pass_turn_without_attacking(&mut g);
    pass_turn_without_attacking(&mut g);
    pass_pair(&mut g);
    pass_pair(&mut g);
    act(&mut g, Action::FinishSearch);
    settle(&mut g);
    let one = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let two = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    crate::flows::attack(&mut g, skeleton);
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    act(
        &mut g,
        Action::Block {
            blocker: one,
            attacker: skeleton,
        },
    );
    reject(&mut g, Action::FinishBlockers);
    act(
        &mut g,
        Action::Block {
            blocker: two,
            attacker: skeleton,
        },
    );
    act(&mut g, Action::FinishBlockers);
}
