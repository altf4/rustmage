use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const HAND: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::RememberCount(AmountValue::OpponentHandSizeExcess),
            Instruction::IfAmountAtLeast {
                value: AmountValue::RememberedCount,
                minimum: 1,
                skip: 4,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::RememberedCount,
                minimum: 4,
                skip: 2,
            },
            Instruction::Draw(PlayerSet::Controller, 3),
            Instruction::Skip(1),
            Instruction::Draw(PlayerSet::Controller, 2),
        ],
    ),
    ..CardRules::EMPTY
};
const LOYALTY: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 64,
            relation: 1,
            other: false,
            tapped: false,
            nonland: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[Instruction::RemoveCountersOfKindScaled {
            subject: Subject::Targets,
            kind: CounterKind::Loyalty,
            amount: AmountValue::Multiple {
                value: &AmountValue::ChosenX,
                factor: 2,
            },
        }],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const COUNTERED: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::PutControlledCreatureCountersWith {
            required: CounterKind::PlusOne,
            kind: CounterKind::PlusOne,
            amount: 1,
        }],
    ),
    ..CardRules::EMPTY
};
const SEARCH: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::CaptureSearchResult,
            Instruction::SearchRequired(SearchSpec {
                filter: SearchFilter::Any,
                maximum: 1,
                destination: SearchDestination::Graveyard,
                reveal: false,
                tapped: false,
            }),
            Instruction::IfSearchedCardHasKinds { kinds: 12, skip: 1 },
            Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::PlusOne,
                amount: 1,
            },
        ],
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn hand_size_thresholds_observe_responses_and_use_a_single_draw_branch() {
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &HAND)]);
    let p = Player::P1;
    for (ours, theirs, response, draws) in [
        (1, 0, false, 0),
        (1, 1, false, 0),
        (1, 2, false, 2),
        (1, 4, false, 2),
        (1, 5, false, 3),
        (1, 5, true, 2),
    ] {
        let mut game = scenario(p);
        for _ in 0..ours {
            spawn(&mut game, p, Card::Forest, Zone::Hand);
        }
        for _ in 0..theirs - usize::from(response) {
            spawn(&mut game, p.other(), Card::Forest, Zone::Hand);
        }
        let response = response.then(|| spawn(&mut game, p.other(), Card::Shock, Zone::Hand));
        let spell = spawn(&mut game, p, opt, Zone::Hand);
        cast(&mut game, spell, None);
        if let Some(response) = response {
            act(&mut game, Action::Pass);
            cast(&mut game, response, Some(Target::Player(p)));
        }
        settle(&mut game);
        assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, draws);
    }
}

#[test]
fn twice_the_announced_x_removes_only_available_loyalty_and_zero_retains_an_opposing_target() {
    let spell = Card::from_name("Silver Scrutiny").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &LOYALTY)]);
    let p = Player::P0;
    for (x, loyalty, survivor) in [(0, 5, Some(5)), (2, 5, Some(1)), (2, 3, None)] {
        let mut game = scenario(p);
        let ours = put(&mut game, p, "Karn, Living Legacy", Zone::Battlefield);
        let theirs = put(
            &mut game,
            p.other(),
            "Karn, Living Legacy",
            Zone::Battlefield,
        );
        game.set_counters(ours, Counters::of(CounterKind::Loyalty, 6));
        game.set_counters(theirs, Counters::of(CounterKind::Loyalty, loyalty));
        game.add_counter(theirs, CounterKind::Stun, 1);
        let spell = spawn(&mut game, p, spell, Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, Action::ChooseX { value: x });
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(ours),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(theirs),
            },
        );
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.counter_count(ours, CounterKind::Loyalty), 6);
        if let Some(remaining) = survivor {
            assert_eq!(game.object_view(theirs).zone, Zone::Battlefield);
            assert_eq!(game.counter_count(theirs, CounterKind::Loyalty), remaining);
            assert_eq!(game.counter_count(theirs, CounterKind::Stun), 1);
        } else {
            assert_eq!(game.object_view(theirs).zone, Zone::Graveyard);
        }
    }
}

#[test]
fn the_required_counter_kind_and_control_both_filter_the_simultaneous_placement() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &COUNTERED)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let plus = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let stun = spawn(&mut game, p, Card::GrizzlyBears, Zone::Battlefield);
    let blank = spawn(&mut game, p, Card::HillGiant, Zone::Battlefield);
    let opponent = spawn(&mut game, p.other(), Card::HillGiant, Zone::Battlefield);
    game.add_counter(plus, CounterKind::PlusOne, 1);
    game.add_counter(stun, CounterKind::Stun, 1);
    game.add_counter(opponent, CounterKind::PlusOne, 1);
    let spell = spawn(&mut game, p, Card::Shock, Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    for (id, count) in [(plus, 2), (stun, 0), (blank, 0), (opponent, 1)] {
        assert_eq!(game.counter_count(id, CounterKind::PlusOne), count);
    }
}

#[test]
fn a_required_private_search_checks_the_chosen_cards_type_and_only_the_original_source() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &SEARCH)]);
    let p = Player::P1;
    let mut parent = scenario(p);
    let source = spawn(&mut parent, p, Card::HillGiant, Zone::Battlefield);
    let nonspell = spawn(&mut parent, p, Card::GrizzlyBears, Zone::Library);
    let instant = spawn(&mut parent, p, Card::Shock, Zone::Library);
    // Scrollshift draws the top card when finishing the blink.
    spawn(&mut parent, p, Card::Forest, Zone::Library);
    let blink = put(&mut parent, p, "Scrollshift", Zone::Hand);
    let original = parent.object_ref(source);
    act(
        &mut parent,
        Action::Activate {
            card: source,
            ability: 0,
            target: None,
            counter_payment: Counters::default(),
            payment: [0; 6],
        },
    );
    for (choice, returns, count) in [
        (nonspell, false, 0),
        (instant, false, 1),
        (instant, true, 0),
    ] {
        let mut game = parent.clone();
        if returns {
            cast(&mut game, blink, Some(Target::Card(source)));
            act(&mut game, Action::Pass);
            act(&mut game, Action::Pass);
            assert_ne!(game.object_ref(source), original);
        }
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(game.state.pending, Pending::EffectSearch { player: p });
        assert!(game.observe(p.other()).actions.is_empty());
        reject(&mut game, Action::FinishSearch);
        let chosen = Action::ChooseSearch { card: choice };
        let checkpoint = game.snapshot();
        let mut indexed = game.clone();
        let slot = game
            .legal_actions()
            .iter()
            .position(|a| a == &chosen)
            .unwrap();
        indexed.apply_index(p, indexed.revision(), slot).unwrap();
        act(&mut game, chosen);
        assert_eq!(game.snapshot(), indexed.snapshot());
        if game.legal_actions().contains(&Action::FinishSearch) {
            act(&mut game, Action::FinishSearch);
        }
        settle(&mut game);
        assert_eq!(game.object_view(choice).zone, Zone::Graveyard);
        assert_eq!(game.counter_count(source, CounterKind::PlusOne), count);
        indexed.restore(&checkpoint).unwrap();
        assert_eq!(indexed.object_view(choice).zone, Zone::Library);
    }
}
