//! Library budget, overlapping permanent cohorts, and a crewed Vehicle's copiable exceptions.
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const LIBRARY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::SelectLibrary(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                count: LibrarySelectionCount::ManaValueBudget {
                    maximum_cards: 7,
                    maximum_total: 4,
                },
                filter: LibrarySelectionFilter::NonlandPermanent,
                optional: true,
                reveal: false,
                remainder: LibraryRemainder::BottomRandom,
            },
            look: LibraryLook::Fixed(7),
            destination: LibraryPickDestination::Battlefield,
            public: false,
            maximum_mana_value: None,
        })],
    ),
    ..CardRules::EMPTY
};
const COUNTERS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::ControlledPermanents(&[
                ControlledPermanentFilter {
                    all_kinds: 1,
                    ..ControlledPermanentFilter::ANY
                },
                ControlledPermanentFilter {
                    subtype: Some("Vehicle"),
                    ..ControlledPermanentFilter::ANY
                },
            ]),
            predicates: &[],
            effect: BattlefieldGroupEffect::AddCounters {
                kind: CounterKind::PlusOne,
                amount: AmountValue::Fixed(2),
                remember: false,
            },
        }],
    ),
    ..CardRules::EMPTY
};

const MECH: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost::ZERO,
        targets: TargetPlan::NONE,
        program: &[Instruction::Crew { minimum: 1 }],
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: false,
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesCrewed {
            first_each_turn: true,
        },
        targets: one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Nonlegendary,
            },
            predicate: &TargetPredicate::CrewedSourceThisTurn,
        }),
        program: &[Instruction::CopyTargetOntoSourceUntilEnd(&CopyExceptions {
            artifact: true,
            vehicle: true,
            base: Some((4, 3)),
            add_keywords: Keywords::FLYING,
            ..CopyExceptions::NONE
        })],
    }],
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 4,
            toughness: 3,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const CLONE: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::CreateCopyToken {
            subject: Subject::Targets,
            amount: 1,
        }],
    ),
    ..CardRules::EMPTY
};

fn pass_to(g: &mut Game, done: impl Fn(&Game) -> bool) {
    for _ in 0..32 {
        if done(g) {
            return;
        }
        choose(g, |a| matches!(a, Action::PutTrigger { .. } | Action::Pass));
    }
    panic!("pending {:?}", g.state.pending);
}
fn crew(g: &mut Game, vehicle: CardId, contributors: &[CardId]) {
    act(
        g,
        Action::AnnounceActivate {
            card: vehicle,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
    for &id in contributors {
        let object = g.object_ref(id);
        act(g, Action::ChooseCrewer { object });
    }
    act(g, Action::FinishCrew);
}

#[test]
fn private_nonland_budget_admits_zero_cost_permanents_and_stages_the_chosen_group() {
    let _rules = fixture_rules::activate(&[(Card::from_name("Opt").unwrap(), &LIBRARY)]);
    let player = Player::P0;
    let mut g = scenario(player);
    let cards = [
        "Mox Jasper",
        "Grizzly Bears",
        "Gleaming Barrier",
        "Hill Giant",
        "Forest",
        "Opt",
        "Mountain",
    ]
    .map(|name| put(&mut g, player, name, Zone::Library));
    let spell = put(&mut g, player, "Opt", Zone::Hand);
    cast(&mut g, spell, None);
    pass_to(&mut g, |g| g.observe(player).library_selection.is_some());
    assert!(g.observe(player.other()).library_selection.is_none());
    for id in &cards[4..] {
        reject(&mut g, Action::SelectLibrary { card: *id });
    }
    for &card in &cards[..3] {
        act(&mut g, Action::SelectLibrary { card });
        assert_eq!(g.object_view(card).zone, Zone::Library);
    }
    reject(&mut g, Action::SelectLibrary { card: cards[3] });
    let snapshot = g.snapshot();
    let revision = g.revision();
    let finish = Action::FinishLibrarySelection;
    let index = g.legal_actions().iter().position(|a| *a == finish).unwrap();
    let mut branch = g.clone();
    branch.apply_index(player, revision, index).unwrap();
    act(&mut g, finish.clone());
    assert_eq!(branch.snapshot(), g.snapshot());
    branch.restore(&snapshot).unwrap();
    assert_eq!(
        branch.apply_index(player, revision, index),
        Err(Error::StaleRevision)
    );
    act(&mut branch, finish);
    settle(&mut branch);
    settle(&mut g);
    assert_eq!(branch.snapshot(), g.snapshot());
    for &id in &cards[..3] {
        assert!(g.on_battlefield(id));
    }
    let mut expected = cards[3..].to_vec();
    expected.sort_unstable();
    let mut bottom = g.state.players[player.index()].library[..4].to_vec();
    bottom.sort_unstable();
    assert_eq!(bottom, expected);
}

#[test]
fn crew_copy_freezes_vehicle_flying_and_base_for_later_copies_and_overlapping_cohorts() {
    let vehicle_card = Card::from_name("Broadcast Rambler").unwrap();
    let _rules = fixture_rules::activate(&[
        (vehicle_card, &MECH),
        (Card::from_name("Opt").unwrap(), &CLONE),
        (Card::from_name("Divination").unwrap(), &COUNTERS),
    ]);
    let player = Player::P0;
    let mut g = scenario(player);
    let source = spawn(&mut g, player, vehicle_card, Zone::Battlefield);
    let uncrewed = spawn(&mut g, player, vehicle_card, Zone::Battlefield);
    let donor = put(&mut g, player, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut g, player, "Hill Giant", Zone::Battlefield);
    let opponent = put(&mut g, player.other(), "Grizzly Bears", Zone::Battlefield);
    crew(&mut g, source, &[donor]);
    let target = Action::ChooseTarget {
        target: Target::Card(donor),
    };
    pass_to(&mut g, |g| g.legal_actions().contains(&target));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(other),
        },
    );
    act(&mut g, target);
    let mut blinked = g.clone();
    blinked.move_object(donor, Zone::Exile);
    blinked.move_object(donor, Zone::Battlefield);
    settle(&mut blinked);
    assert_eq!(blinked.object_view(source).name, "Broadcast Rambler");
    settle(&mut g);
    let copy_spell = put(&mut g, player, "Opt", Zone::Hand);
    cast(&mut g, copy_spell, Some(Target::Card(source)));
    settle(&mut g);
    let token = (0..g.state.objects.len() as CardId)
        .find(|&id| g.state.objects[id as usize].is_token() && g.on_battlefield(id))
        .unwrap();
    for id in [source, token] {
        let view = g.object_view(id);
        assert_eq!(view.name, "Grizzly Bears");
        assert_eq!(stats(&g, id), (4, 3));
        assert_eq!(g.current_kinds(id) & 17, 17);
        assert!(view.has_subtype("Bear") && view.has_subtype("Vehicle"));
        assert!(view.keywords.contains(Keywords::FLYING));
    }
    let counters_spell = put(&mut g, player, "Divination", Zone::Hand);
    cast(&mut g, counters_spell, None);
    settle(&mut g);
    for id in [source, token, uncrewed, donor, other] {
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), 2);
    }
    assert_eq!(g.counter_count(opponent, CounterKind::PlusOne), 0);
    g.state.step = Step::End;
    let turn = g.state.turn;
    pass_to(&mut g, |g| g.state.turn > turn);
    assert_eq!(g.object_view(source).name, "Broadcast Rambler");
    assert_eq!(g.object_view(token).name, "Grizzly Bears");
    assert!(g.object_view(token).has_subtype("Vehicle"));
    assert_eq!(stats(&g, token), (6, 5));
}
