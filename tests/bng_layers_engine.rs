//! Continuous keyword prohibitions and public creature-entry history.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

macro_rules! opposing_prohibition {
    ($key:expr) => {
        CardRules {
            effect: Effect::Creature(3, 3),
            static_groups: &[
                StaticAbilityGroup {
                    line: 0,
                    first_layer: AbilityLayer::Ability,
                    fragments: &[StaticAbilityFragment::KeywordGrant(
                        KeywordGrant::controlled(CREATURE_KIND, false, $key),
                    )],
                },
                StaticAbilityGroup {
                    line: 1,
                    first_layer: AbilityLayer::Ability,
                    fragments: &[StaticAbilityFragment::OpposingCreatureKeywordProhibition(
                        $key,
                    )],
                },
            ],
            ..CardRules::EMPTY
        }
    };
}

const CYCLE: &[(Keywords, CardRules)] = &[
    (Keywords::FLYING, opposing_prohibition!(Keywords::FLYING)),
    (Keywords::TRAMPLE, opposing_prohibition!(Keywords::TRAMPLE)),
    (
        Keywords::FIRST_STRIKE,
        opposing_prohibition!(Keywords::FIRST_STRIKE),
    ),
    (
        Keywords::DEATHTOUCH,
        opposing_prohibition!(Keywords::DEATHTOUCH),
    ),
    (
        Keywords::HEXPROOF,
        opposing_prohibition!(Keywords::HEXPROOF),
    ),
];

const LAST_TURN: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::AnotherCreatureEnteredLastTurn,
            event: &TriggerCondition::EACH_UPKEEP,
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};

#[track_caller]
fn branch(g: &mut Game, action: Action) {
    let actor = g.actor().unwrap();
    let index = g.legal_actions().iter().position(|a| *a == action).unwrap();
    let saved = g.snapshot();
    let mut child = g.clone();
    child.apply_index(actor, g.revision(), index).unwrap();
    act(g, action);
    assert_eq!(child.snapshot(), g.snapshot());
    child.restore(&saved).unwrap();
    assert_eq!(child.snapshot(), saved);
}

#[test]
fn each_prohibition_beats_a_later_copy_and_keeps_independent_grants() {
    for &(key, ref rules) in CYCLE {
        let _guard = fixture_rules::activate(&[(Card::HillGiant, rules)]);
        for p in [Player::P0, Player::P1] {
            let q = p.other();
            let mut g = scenario(p);
            let before = put(&mut g, q, "Bear Cub", Zone::Battlefield);
            g.grant_keyword_effects(&[before], g.object_ref(before), key);
            let source = put(&mut g, p, "Hill Giant", Zone::Battlefield);
            let late = put(&mut g, q, "Bear Cub", Zone::Battlefield);
            let own = put(&mut g, p, "Bear Cub", Zone::Battlefield);
            assert!(g.keywords(source).contains(key));
            assert!(!g.keywords(before).contains(key));
            g.grant_keyword_effects(
                &[own, late],
                g.object_ref(source),
                key.union(Keywords::HASTE),
            );
            assert!(g.keywords(own).contains(key.union(Keywords::HASTE)));
            assert!(g.keywords(late).contains(Keywords::HASTE));
            assert!(!g.keywords(late).contains(key));
            let opposing = put(&mut g, q, "Hill Giant", Zone::Battlefield);
            for id in [source, opposing, own, before, late] {
                assert!(!g.keywords(id).contains(key));
            }
            g.move_object(opposing, Zone::Graveyard);
            assert!(g.keywords(own).contains(key));
            g.move_object(source, Zone::Graveyard);
            assert!(g.keywords(before).contains(key));
            assert!(g.keywords(own).contains(key));
            assert!(!g.keywords(late).contains(key));
            assert!(g.keywords(late).contains(Keywords::HASTE));
        }
    }
}

#[test]
fn static_and_counter_flying_resume_but_a_blocked_spell_grant_never_starts() {
    let _guard = fixture_rules::activate(&[(Card::HillGiant, &CYCLE[0].1)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let printed = put(&mut g, p, "Shivan Dragon", Zone::Battlefield);
    let bearer = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let marked = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let plain = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    g.add_counter(marked, CounterKind::Flying, 1);
    let aura = put(&mut g, p, "Flight", Zone::Hand);
    cast(&mut g, aura, Some(Target::Card(bearer)));
    settle(&mut g);
    let trick = put(&mut g, p, "Aerial Maneuver", Zone::Hand);
    cast(&mut g, trick, Some(Target::Card(plain)));
    act(&mut g, Action::Pass);
    branch(&mut g, Action::Pass);
    for id in [printed, bearer, marked, plain] {
        assert!(!g.keywords(id).contains(Keywords::FLYING));
    }
    assert!(g.keywords(plain).contains(Keywords::FIRST_STRIKE));
    assert_eq!(stats(&g, plain), (3, 3));
    let blank = put(&mut g, p, "Mystic Subdual", Zone::Hand);
    cast(&mut g, blank, Some(Target::Card(source)));
    settle(&mut g);
    for id in [printed, bearer, marked] {
        assert!(g.keywords(id).contains(Keywords::FLYING));
    }
    assert!(!g.keywords(plain).contains(Keywords::FLYING));
    g.move_object(blank, Zone::Graveyard);
    assert!(!g.keywords(printed).contains(Keywords::FLYING));
    assert_eq!(g.counter_count(marked, CounterKind::Flying), 1);
}

#[test]
fn hexproof_prohibition_removes_restricted_forms_for_real_spell_targets() {
    const RESTRICTED: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        keywords: Keywords::hexproof_from_color(ChoiceColor::Red)
            .union(Keywords::HEXPROOF_INSTANTS)
            .union(Keywords::HEXPROOF_MONOCOLORED)
            .union(Keywords::REACH),
        ..CardRules::EMPTY
    };
    let _guard = fixture_rules::activate(&[
        (Card::HillGiant, &CYCLE[4].1),
        (Card::GrizzlyBears, &RESTRICTED),
    ]);
    let p = Player::P1;
    let mut g = scenario(p);
    let enemy = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    let target = Some(Target::Card(enemy));
    let can_target = |g: &Game| {
        g.legal_actions().iter().any(
            |a| matches!(a, Action::Cast { card, target: t, .. } if *card == spell && *t == target),
        )
    };
    assert!(!can_target(&g));
    let source = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    assert!(!g.keywords(enemy).intersects(Keywords::HEXPROOF_ABILITIES));
    assert!(g.keywords(enemy).contains(Keywords::REACH));
    assert!(can_target(&g));
    cast(&mut g, spell, target);
    g.move_object(source, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.state.objects[enemy as usize].damage, 0);
}

#[test]
fn identical_keyword_grants_and_prohibitions_share_battlefield_work() {
    let _guard = fixture_rules::activate(&[(Card::HillGiant, &CYCLE[0].1)]);
    for n in [40, 171] {
        let mut g = scenario(Player::P0);
        for _ in 0..n {
            put(&mut g, Player::P0, "Hill Giant", Zone::Battlefield);
            put(&mut g, Player::P1, "Shivan Dragon", Zone::Battlefield);
        }
        let size = g.state.objects.len();
        Game::take_layer_six_dependency_rows();
        Game::limit_next_legality_check(200 * size);
        let layers = g
            .check_work(|| ability_evaluation::evaluate_abilities(&g))
            .unwrap();
        let rows = Game::take_layer_six_dependency_rows();
        assert!((1..=6 * size).contains(&rows), "{rows} dependency rows");
        for (i, object) in g.state.objects.iter().enumerate() {
            if object.zone == Zone::Battlefield {
                assert_eq!(
                    layers.result.objects[i].keywords.contains(Keywords::FLYING),
                    object.controller == Player::P0
                );
            }
        }
    }
}

fn next_upkeep(g: &mut Game) {
    g.state.step = Step::End;
    g.give_priority();
    act(g, Action::Pass);
    branch(g, Action::Pass);
    assert_eq!(g.state.step, Step::Upkeep);
}

#[test]
fn previous_entries_exclude_the_source_but_include_a_prior_incarnation() {
    let _guard = fixture_rules::activate(&[(Card::HillGiant, &LAST_TURN)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let source = put(&mut g, p, "Hill Giant", Zone::Hand);
        cast(&mut g, source, None);
        settle(&mut g);
        let opposing = put(&mut g, p.other(), "Bear Cub", Zone::Hand);
        g.move_object(opposing, Zone::Battlefield);
        let mut only = g.clone();
        next_upkeep(&mut only);
        assert!(only.state.stack.is_empty());
        assert_eq!(
            only.observe(p).previous_creature_entries[p.index()],
            PreviousCreatureEntries::Only(g.object_ref(source))
        );
        let old = g.object_ref(source);
        g.move_object(source, Zone::Exile);
        g.move_object(source, Zone::Battlefield);
        assert_ne!(old, g.object_ref(source));
        next_upkeep(&mut g);
        assert_eq!(g.state.stack.len(), 1);
        g.move_object(source, Zone::Graveyard);
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
    }
}

#[test]
fn last_turn_entries_are_public_and_do_not_reveal_the_upkeep_draw() {
    let _guard = fixture_rules::activate(&[(Card::HillGiant, &LAST_TURN)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p);
        let token = Card::from_name("@token/626a64b3de0602628359e30d").unwrap();
        g.create_tokens(p, token, 2, false);
        let first = put(&mut g, p, "Bear Cub", Zone::Hand);
        g.move_object(first, Zone::Battlefield);
        g.move_object(first, Zone::Graveyard);
        put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let draw = put(&mut g, p, "Shock", Zone::Library);
        g.add_extra_turn(p, false);
        next_upkeep(&mut g);
        assert_eq!(g.state.active, p);
        assert_eq!(g.state.stack.len(), 1);
        assert!(g.state.creature_entry_history.is_none());
        let evidence = g.observe(p).previous_creature_entries;
        assert_eq!(evidence, g.observe(p.other()).previous_creature_entries);
        assert_eq!(evidence[p.index()], PreviousCreatureEntries::Multiple);
        reject(&mut g, Action::FinishTargets);
        act(&mut g, Action::Pass);
        branch(&mut g, Action::Pass);
        assert_eq!(g.object_view(draw).zone, Zone::Hand);
        assert!(
            !g.observe(p.other())
                .known_hand
                .contains(&g.object_ref(draw))
        );
        g.begin_step(Step::Upkeep);
        g.give_priority();
        g.prepare_triggers();
        assert_eq!(g.state.stack.len(), 1);
        settle(&mut g);
        g.state.turn_skips.get_or_insert_default()[p.other().index()] = 1;
        next_upkeep(&mut g);
        assert_eq!(g.state.active, p);
        assert!(g.state.stack.is_empty());
    }
}

#[test]
fn a_single_departed_entrant_counts_by_its_original_side_without_an_observer() {
    let _guard = fixture_rules::activate(&[(Card::HillGiant, &LAST_TURN)]);
    for p in [Player::P0, Player::P1] {
        let mut g = scenario(p.other());
        let creature = put(&mut g, p, "Bear Cub", Zone::Hand);
        g.move_object(creature, Zone::Battlefield);
        let entry = g.object_ref(creature);
        g.state.objects[creature as usize].controller = p.other();
        g.move_object(creature, Zone::Exile);
        put(&mut g, p, "Hill Giant", Zone::Battlefield);
        put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        next_upkeep(&mut g);
        assert_eq!(g.state.stack.len(), 1);
        assert_eq!(g.state.stack[0].controller, p);
        assert_eq!(
            g.observe(p.other()).previous_creature_entries[p.index()],
            PreviousCreatureEntries::Only(entry)
        );
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
        assert_eq!(g.state.players[p.other().index()].cards_drawn_this_turn, 0);
    }
}
