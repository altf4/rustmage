//! Exact objects keep declaration, search and delayed-death receipts across priority.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const GROW: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[Instruction::DoubleTargetPowerTimes(AmountValue::ChosenX)],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const TRAMPLE: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledCreatureAttacksWithEqualPowerToughness,
        targets: TargetPlan::NONE,
        program: &[Instruction::GrantKeywords {
            subject: Subject::Entering,
            keywords: Keywords::TRAMPLE,
        }],
    }],
    ..CardRules::EMPTY
};
const DEATH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[Instruction::TriggerWhenTargetDiesThisTurn(0)],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 2)],
    }],
    ..CardRules::EMPTY
};
const LAND: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CaptureSearchResult,
            Instruction::Search(SearchSpec {
                filter: SearchFilter::BasicLand,
                maximum: 1,
                destination: SearchDestination::Battlefield,
                tapped: true,
                reveal: false,
            }),
            Instruction::AnimateSearchResultWithCounters {
                spec: AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Additional(&["Fractal"]),
                    base: Some((0, 0)),
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::Permanent,
                },
                colors: (1 << 1) | (1 << 4),
                counter: CounterKind::PlusOne,
                amount: AmountValue::Stat(StatValue::LandsEnteredThisTurn),
            },
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn a_delayed_death_trigger_keeps_the_selected_target_group_and_exact_incarnation() {
    const TWO_TARGETS: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::creature_you_control()),
                TargetSpec::one(TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 1 | 64,
                    relation: 1,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                }),
            ]),
            &[
                Instruction::SelectGroup(1),
                Instruction::TriggerWhenTargetDiesThisTurn(0),
            ],
        ),
        triggers: DEATH.triggers,
        ..CardRules::EMPTY
    };
    let spell = Card::from_name("Opt").unwrap();
    let _scope = fixture_rules::activate(&[(spell, &TWO_TARGETS)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let first = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let second = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let source = spawn(&mut game, p, spell, Zone::Hand);
    announce(
        &mut game,
        source,
        &[Target::Card(first), Target::Card(second)],
    );
    settle(&mut game);
    let saved = game.snapshot();

    let kill = put(&mut game, p, "Murder", Zone::Hand);
    cast(&mut game, kill, Some(Target::Card(first)));
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 20);
    let kill = put(&mut game, p, "Murder", Zone::Hand);
    cast(&mut game, kill, Some(Target::Card(second)));
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 22);

    game.restore(&saved).unwrap();
    game.move_object(second, Zone::Hand);
    game.move_object(second, Zone::Battlefield);
    let kill = put(&mut game, p, "Murder", Zone::Hand);
    cast(&mut game, kill, Some(Target::Card(second)));
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 20);
}

#[test]
fn repeated_doubling_preserves_signed_power_toughness_and_an_independent_x() {
    let x = Card::from_name("Exsanguinate").unwrap();
    let _scope = fixture_rules::activate(&[(x, &GROW)]);
    let p = Player::P0;
    for initial in [-2, 0, 2] {
        let mut game = scenario(p);
        let creature = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        game.state.objects[creature as usize].growth.power = initial - 2;
        let spell = spawn(&mut game, p, x, Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, Action::ChooseX { value: 3 });
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(creature),
            },
        );
        pay(&mut game);
        settle(&mut game);
        assert_eq!(stats(&game, creature), (initial * 8, 2));
        game.state.step = Step::Main2;
        let turn = game.state.turn;
        for _ in 0..24 {
            if game.state.turn != turn {
                break;
            }
            act(&mut game, Action::Pass);
        }
        assert_ne!(game.state.turn, turn);
        assert_eq!(stats(&game, creature), (2, 2));
    }
}

#[test]
fn a_declaration_uses_effective_equal_stats_and_only_its_exact_attacker_gains_trample() {
    let observer = Card::from_name("Short Bow").unwrap();
    let _scope = fixture_rules::activate(&[(observer, &TRAMPLE)]);
    let p = Player::P1;
    let mut game = scenario(p);
    spawn(&mut game, p, observer, Zone::Battlefield);
    let equal = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let unequal = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    game.state.objects[unequal as usize].growth.power = 1;
    let idle = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: equal });
    act(&mut game, Action::Attack { card: unequal });
    act(&mut game, Action::FinishAttackers);
    // No intervening-if. Changing stats before the trigger resolves cannot switch the recipient.
    game.state.objects[unequal as usize].growth.power = 0;
    game.state.objects[equal as usize].growth.power = 1;
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(
        game.state.stack[0].entering_object,
        Some(game.object_ref(equal))
    );
    settle(&mut game);
    assert!(game.keywords(equal).contains(Keywords::TRAMPLE));
    assert!(!game.keywords(unequal).contains(Keywords::TRAMPLE));
    assert!(!game.keywords(idle).contains(Keywords::TRAMPLE));
}

#[test]
fn another_effect_can_kill_the_exact_marked_target_but_a_later_incarnation_cannot_trigger() {
    let opt = Card::from_name("Opt").unwrap();
    let _scope = fixture_rules::activate(&[(opt, &DEATH)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let target = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let spell = spawn(&mut g, p, opt, Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(target)));
    settle(&mut g);
    let checkpoint = g.snapshot();
    let mut stale = g.clone();
    stale.move_object(target, Zone::Hand);
    stale.move_object(target, Zone::Battlefield);
    for (game, expected) in [(&mut g, 22), (&mut stale, 20)] {
        let removal = put(game, p, "Shock", Zone::Hand);
        cast(game, removal, Some(Target::Card(target)));
        settle(game);
        assert_eq!(game.object_view(target).zone, Zone::Graveyard);
        assert_eq!(game.state.players[p.index()].life, expected);
    }
    stale.restore(&checkpoint).unwrap();
    assert_eq!(stale.object_view(target).zone, Zone::Battlefield);
}

#[test]
fn only_the_searched_land_becomes_a_colored_creature_counting_its_own_entry() {
    let opt = Card::from_name("Opt").unwrap();
    let _scope = fixture_rules::activate(&[(opt, &LAND)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let prior = put(&mut g, p, "Island", Zone::Hand);
    act(&mut g, Action::PlayLand { card: prior });
    let chosen = put(&mut g, p, "Mountain", Zone::Library);
    let spell = spawn(&mut g, p, opt, Zone::Hand);
    cast(&mut g, spell, None);
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    let checkpoint = g.snapshot();
    let mut declined = g.clone();
    act(&mut declined, Action::FinishSearch);
    settle(&mut declined);
    assert_eq!(declined.object_view(chosen).zone, Zone::Library);
    let action = Action::ChooseSearch { card: chosen };
    let mut indexed = g.clone();
    let ordinal = g.legal_actions().iter().position(|a| a == &action).unwrap();
    indexed.apply_index(p, indexed.revision(), ordinal).unwrap();
    act(&mut g, action);
    assert_eq!(g.snapshot(), indexed.snapshot());
    for game in [&mut g, &mut indexed] {
        if game.legal_actions().contains(&Action::FinishSearch) {
            act(game, Action::FinishSearch);
        }
        settle(game);
        let view = game.object_view(chosen);
        assert_eq!(view.zone, Zone::Battlefield);
        assert!(view.tapped);
        assert_eq!(view.kinds & 3, 3);
        assert_eq!(view.colors, 18);
        assert!(view.has_subtype("Mountain"));
        assert!(view.has_subtype("Fractal"));
        assert_eq!(stats(game, chosen), (2, 2));
        assert_eq!(game.counter_count(chosen, CounterKind::PlusOne), 2);
        assert_eq!(game.object_view(prior).kinds & 1, 0);
    }
    indexed.restore(&checkpoint).unwrap();
    assert_eq!(indexed.object_view(chosen).zone, Zone::Library);
}
