//! Independent counter occurrences and source-bound rule events.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules, one},
        *,
    },
    engine::*,
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn branch(game: &mut Game, action: Action) {
    let saved = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let mut child = game.clone();
    child
        .apply_index(game.actor().unwrap(), game.revision(), index)
        .unwrap();
    act(game, action);
    assert_eq!(game.snapshot(), child.snapshot());
    child.restore(&saved).unwrap();
    assert_eq!(child.snapshot(), saved);
}

const INDIVIDUAL: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::PlusOne, 2)],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEachCounterAdded(CounterKind::PlusOne),
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::RemoveCountersOfKind {
            subject: Subject::Targets,
            kind: CounterKind::PlusOne,
            amount: AmountValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};

fn choose_both(game: &mut Game, first: CardId, second: CardId) {
    assert_eq!(game.state.ordering_triggers.len(), 2);
    choose(game, |a| matches!(a, Action::PutTrigger { .. }));
    for id in [first, second] {
        branch(
            game,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(game, Action::FinishTargets);
        }
    }
    assert_eq!(game.state.stack.len(), 2);
    settle(game);
}

#[test]
fn each_committed_counter_gets_its_own_target_on_entry_and_after_doubling() {
    let _rules = fixture_rules::activate(&[(named("Grizzly Bears"), &INDIVIDUAL)]);
    for p in [Player::P0, Player::P1] {
        let mut game = scenario(p);
        let [a, b] =
            ["Bear Cub", "Hill Giant"].map(|n| put(&mut game, p.other(), n, Zone::Battlefield));
        for id in [a, b] {
            game.add_counter(id, CounterKind::PlusOne, 1);
        }
        let source = put(&mut game, p, "Grizzly Bears", Zone::Hand);
        cast(&mut game, source, None);
        passes(&mut game);
        choose_both(&mut game, a, b);
        for id in [a, b] {
            assert_eq!(game.counter_count(id, CounterKind::PlusOne), 0);
        }

        let mut prevented = game.clone();
        put(&mut prevented, p.other(), "Solemnity", Zone::Battlefield);
        let spell = put(&mut prevented, p, "Basri's Solidarity", Zone::Hand);
        cast(&mut prevented, spell, None);
        settle(&mut prevented);
        assert_eq!(prevented.counter_count(source, CounterKind::PlusOne), 2);

        put(&mut game, p, "Doubling Season", Zone::Battlefield);
        let spell = put(&mut game, p, "Basri's Solidarity", Zone::Hand);
        cast(&mut game, spell, None);
        passes(&mut game);
        // An opposing creature is a legal target even if it has no counter.
        choose_both(&mut game, a, a);
        assert_eq!(game.counter_count(source, CounterKind::PlusOne), 4);
    }
}

const SCRY_WATCHER: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Scried,
        &[Instruction::gain_life(1)],
    )],
    ..CardRules::EMPTY
};

const ARRANGE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::scry(0),
            Instruction::surveil(1),
            Instruction::scry(3),
            Instruction::scry(1),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn scry_triggers_once_per_positive_instruction_even_when_nothing_goes_to_bottom() {
    let _rules = fixture_rules::activate(&[
        (named("Opt"), &ARRANGE),
        (named("Doubling Season"), &SCRY_WATCHER),
    ]);
    let p = Player::P1;
    let mut game = scenario(p);
    for owner in [p, p.other()] {
        put(&mut game, owner, "Doubling Season", Zone::Battlefield);
    }
    let spell = put(&mut game, p, "Opt", Zone::Hand);
    cast(&mut game, spell, None);
    passes(&mut game);
    for _ in 0..5 {
        assert_eq!(game.actor(), Some(p));
        assert!(game.observe(p.other()).known_library_top[p.index()].is_none());
        choose(&mut game, |a| {
            matches!(
                a,
                Action::ArrangeLibrary {
                    destination: LibraryDestination::Top,
                    ..
                }
            )
        });
    }
    assert_eq!(game.state.ordering_triggers.len(), 2);
    choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 22);
    assert_eq!(game.state.players[p.other().index()].life, 20);
}

// This carrier's second ability isolates the fixed-value version of the same rule.
const MONSTER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Green])),
            &[
                Instruction::ActivationXWithMinimum {
                    symbols: 2,
                    minimum: 0,
                },
                Instruction::Monstrosity(AmountValue::ChosenX),
            ],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Red])),
            &[Instruction::Monstrosity(AmountValue::Fixed(3))],
        ),
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfBecomesMonstrous,
        &[Instruction::CreateSizedTokenBatch {
            token: Card(9599),
            size_and_count: AmountValue::ChosenX,
        }],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::REACH).when(StatValue::SourceMonstrous),
        )],
    }],
    ..CardRules::EMPTY
};

fn monster_action(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn activate_x(game: &mut Game, source: CardId, value: u32) {
    act(game, monster_action(source, 0));
    branch(game, Action::ChooseX { value });
    pay(game);
}

fn tokens(game: &Game) -> Vec<CardId> {
    game.state
        .objects
        .iter()
        .enumerate()
        .filter(|(_, o)| o.zone == Zone::Battlefield && o.is_token())
        .map(|(i, _)| i as CardId)
        .collect()
}

#[test]
fn monstrosity_binds_the_first_resolving_x_and_copies_sampled_bases_only() {
    let _rules = fixture_rules::activate(&[(named("Grizzly Bears"), &MONSTER)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    assert!(!game.keywords(source).contains(Keywords::REACH));
    let mut scarce = game.clone();
    scarce.state.players[p.index()].mana = [0, 0, 0, 0, 1, 3];
    act(&mut scarce, monster_action(source, 0));
    reject(&mut scarce, Action::ChooseX { value: 2 });
    activate_x(&mut game, source, 1);
    activate_x(&mut game, source, 2);
    let mut blink = game.clone();
    blink.move_object(source, Zone::Exile);
    blink.move_object(source, Zone::Battlefield);
    settle(&mut blink);
    assert!(!blink.object_view(source).monstrous);
    assert!(tokens(&blink).is_empty());

    act(&mut game, Action::Pass);
    branch(&mut game, Action::Pass);
    assert_eq!(game.state.stack.len(), 2);
    assert_eq!(game.state.stack.last().unwrap().x, Some(2));
    assert!(game.object_view(source).monstrous);
    assert!(game.keywords(source).contains(Keywords::REACH));
    let mut departed = game.clone();
    departed.move_object(source, Zone::Graveyard);
    settle(&mut departed);
    assert_eq!(tokens(&departed).len(), 2);
    assert!(!departed.object_view(source).monstrous);

    settle(&mut game);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 2);
    let created = tokens(&game);
    assert_eq!(created.len(), 2);
    let copy = put(&mut game, p, "Quasiduplicate", Zone::Hand);
    cast(&mut game, copy, Some(Target::Card(created[0])));
    settle(&mut game);
    assert_eq!(tokens(&game).len(), 3);
    for id in tokens(&game) {
        assert_eq!(
            game.copiable_recipe(game.object_ref(id)).copiable_base(),
            Some(Stats {
                power: 2,
                toughness: 2
            })
        );
        assert_eq!(game.counter_count(id, CounterKind::PlusOne), 0);
    }
    let copy = put(&mut game, p, "Quasiduplicate", Zone::Hand);
    cast(&mut game, copy, Some(Target::Card(source)));
    settle(&mut game);
    let copied = *tokens(&game).last().unwrap();
    assert!(!game.object_view(copied).monstrous);
    assert!(!game.keywords(copied).contains(Keywords::REACH));
    game.pay_counters(source, &Counters::of(CounterKind::PlusOne, 2));
    game.change_controller(game.object_ref(source), p.other());
    for viewer in [p, p.other()] {
        assert!(
            game.observe(viewer)
                .objects
                .iter()
                .find(|o| o.id == source)
                .unwrap()
                .monstrous
        );
    }
    assert!(game.keywords(source).contains(Keywords::REACH));
    let frog = put(&mut game, p, "Turn to Frog", Zone::Hand);
    cast(&mut game, frog, Some(Target::Card(source)));
    settle(&mut game);
    assert!(game.object_view(source).monstrous);
    assert!(!game.keywords(source).contains(Keywords::REACH));
}

#[test]
fn zero_prevented_and_doubled_counters_do_not_determine_monstrosity() {
    let _rules = fixture_rules::activate(&[(named("Grizzly Bears"), &MONSTER)]);
    let p = Player::P1;
    for (provider, amount, counters, count) in [
        (None, 0, 0, 0),
        (Some("Solemnity"), 2, 0, 2),
        (Some("Doubling Season"), 2, 4, 4),
    ] {
        let mut game = scenario(p);
        let source = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        if let Some(provider) = provider {
            put(&mut game, p, provider, Zone::Battlefield);
        }
        activate_x(&mut game, source, amount);
        passes(&mut game);
        assert_eq!(game.state.stack.last().unwrap().x, Some(amount));
        assert!(game.object_view(source).monstrous);
        settle(&mut game);
        assert_eq!(game.counter_count(source, CounterKind::PlusOne), counters);
        assert_eq!(tokens(&game).len(), count);
        for id in tokens(&game) {
            assert_eq!(game.stats(id).power, i128::from(amount));
            assert_eq!(game.stats(id).toughness, i128::from(amount));
        }
        // Payment is still legal. The resolution does nothing.
        act(&mut game, monster_action(source, 1));
        pay(&mut game);
        settle(&mut game);
        assert_eq!(tokens(&game).len(), count);
        assert_eq!(game.counter_count(source, CounterKind::PlusOne), counters);
    }
}
