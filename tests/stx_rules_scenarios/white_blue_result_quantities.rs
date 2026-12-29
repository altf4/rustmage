use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::{cards::*, engine::*};

const MODAL_X: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Recover a card within the chosen limit",
            targets: one(TargetRule::ManaValueAtMost {
                base: &TargetRule::Object {
                    zone: TargetZone::Graveyard,
                    kinds: 1,
                    relation: 0,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                amount: AmountValue::ChosenX,
                maximum: None,
            }),
            program: &[Instruction::ReturnToHand],
        },
        SpellMode {
            text: "Destroy an opposing creature",
            targets: one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 1,
                relation: 1,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            program: &[Instruction::Destroy],
        },
    ]),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const RESTRICTED_MANA: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::Fixed([0, 2, 0, 0, 0, 0]),
            quality: &ManaQuality {
                restriction: ManaRestriction::SpellManaValueAtLeast(4),
                spell_bonus: ManaSpellBonus::None,
                retention: ManaRetention::Step,
            },
        })],
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn temporary_base_stats_let_crew_expire_without_removing_the_crew_ability() {
    const EFFECT: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::Creature),
            &[Instruction::SetTargetCreatureBaseUntilNextTurn {
                power: 0,
                toughness: 2,
            }],
        ),
        ..CardRules::EMPTY
    };
    let spell = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(spell, &EFFECT)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let vehicle = put(&mut game, p, "Reckoner Bankbuster", Zone::Battlefield);
    let crew = ["Hill Giant", "Hill Giant", "Hill Giant"]
        .map(|name| put(&mut game, p, name, Zone::Battlefield));
    let estimator = spawn(&mut game, p, spell, Zone::Hand);
    let crew_vehicle = |game: &mut Game, pilot| {
        act(
            game,
            Action::AnnounceActivate {
                card: vehicle,
                ability: 1,
                counter_payment: Counters::default(),
            },
        );
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(game);
        }
        act(
            game,
            Action::ChooseCrewer {
                object: game.object_ref(pilot),
            },
        );
        act(game, Action::FinishCrew);
        settle(game);
    };
    let next_turn = |game: &mut Game| {
        let previous = game.state.turn;
        for _ in 0..40 {
            if game.state.turn > previous {
                return;
            }
            choose(game, |action| {
                matches!(
                    action,
                    Action::Pass | Action::FinishAttackers | Action::FinishBlockers
                )
            });
        }
        panic!("the next turn did not begin");
    };
    crew_vehicle(&mut game, crew[0]);
    game.add_counter(vehicle, CounterKind::PlusOne, 1);
    cast(&mut game, estimator, Some(Target::Card(vehicle)));
    settle(&mut game);
    assert_eq!(stats(&game, vehicle), (1, 3));
    next_turn(&mut game);
    assert!(!game.is_creature(vehicle));
    act(&mut game, Action::Pass);
    crew_vehicle(&mut game, crew[1]);
    assert_eq!(stats(&game, vehicle), (1, 3));
    next_turn(&mut game);
    assert!(!game.is_creature(vehicle));
    crew_vehicle(&mut game, crew[2]);
    assert_eq!(stats(&game, vehicle), (5, 5));
}

#[test]
fn an_unannounced_x_spell_can_be_funded_only_by_its_alternative_color_split() {
    const HYBRID: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::ChosenX,
            )],
        ),
        extras: &CardExtras {
            x_symbols: 1,
            cost_alternatives: &[ManaCost {
                generic: 2,
                colored: [0, 0, 0, 1, 0, 0],
            }],
            cost_alternative_guard: Some(StepGuard::Expression {
                value: StatValue::CONTROLLER_LANDS,
                minimum: Some(1),
                maximum: None,
            }),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let card = Card::from_name("Silver Scrutiny").unwrap();
    let _fixture = fixture_rules::activate(&[(card, &HYBRID)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let spell = spawn(&mut game, p, card, Zone::Hand);
    let begin = Action::AnnounceCast { card: spell };
    game.state.players[p.index()].mana = [0, 0, 0, 0, 0, 5];
    reject(&mut game, begin.clone());
    game.state.players[p.index()].mana = [0, 0, 0, 1, 0, 4];
    reject(&mut game, begin.clone());
    let land = put(&mut game, p, "Forest", Zone::Battlefield);
    game.state.objects[land as usize].tapped = true;
    act(&mut game, begin);
    reject(&mut game, Action::ChooseX { value: 3 });
    act(&mut game, Action::ChooseX { value: 2 });
    if matches!(game.state.pending, Pending::SpellCost { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::ChooseSpellCost { .. })
        });
    }
    pay(&mut game);
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().payment,
        [0, 0, 0, 1, 0, 4]
    );
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 2);
}

#[test]
fn an_uncapped_mode_can_pay_a_target_tax_with_mana_enabled_by_choosing_x() {
    let definition = Card::from_name("Silver Scrutiny").unwrap();
    let provider = Card::from_name("Ghost Vacuum").unwrap();
    let _scope = fixture_rules::activate(&[(definition, &MODAL_X), (provider, &RESTRICTED_MANA)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let spell = spawn(&mut game, p, definition, Zone::Hand);
    let mana = spawn(&mut game, p, provider, Zone::Battlefield);
    let enemy = put(
        &mut game,
        p.other(),
        "Hinata, Dawn-Crowned",
        Zone::Battlefield,
    );
    game.state.players[p.index()].mana = [0, 0, 0, 0, 0, 3];
    choose(
        &mut game,
        |action| matches!(action, Action::ActivateMana {card, ..} if *card == mana),
    );
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(&mut game, Action::ChooseMode { mode: 0 });
    act(&mut game, Action::ChooseMode { mode: 1 });
    reject(&mut game, Action::ChooseX { value: 1 });
    act(&mut game, Action::ChooseX { value: 2 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
}

#[test]
fn a_mode_before_x_requires_an_affordable_legal_target_for_its_own_x_range() {
    let definition = Card::from_name("Silver Scrutiny").unwrap();
    let _scope = fixture_rules::activate(&[(definition, &MODAL_X)]);
    let p = Player::P0;
    let mut game = scenario(p);
    let spell = spawn(&mut game, p, definition, Zone::Hand);
    let buried = put(&mut game, p, "Hill Giant", Zone::Graveyard);
    let announce = Action::AnnounceCast { card: spell };
    let recover = Action::ChooseMode { mode: 0 };
    let destroy = Action::ChooseMode { mode: 1 };

    game.state.players[p.index()].mana = [0, 2, 0, 0, 0, 3];
    reject(&mut game, announce.clone());
    let enemy = put(&mut game, p.other(), "Goblin Piker", Zone::Battlefield);
    let before = game.snapshot();
    act(&mut game, announce.clone());
    reject(&mut game, recover.clone());
    act(&mut game, destroy);
    act(&mut game, Action::ChooseX { value: 0 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);

    game.restore(&before).unwrap();
    game.state.players[p.index()].mana[5] = 4;
    act(&mut game, announce);
    let mut indexed = game.clone();
    let index = indexed
        .legal_actions()
        .iter()
        .position(|a| a == &recover)
        .unwrap();
    indexed.apply_index(p, indexed.revision(), index).unwrap();
    act(&mut game, recover);
    assert_eq!(game.snapshot(), indexed.snapshot());
    reject(&mut game, Action::ChooseX { value: 3 });
    act(&mut game, Action::ChooseX { value: 4 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(buried),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(buried).zone, Zone::Hand);
}

#[test]
fn a_target_tax_preserves_the_funded_modes_x_domain_and_free_casts_use_zero() {
    let definition = Card::from_name("Silver Scrutiny").unwrap();
    let _scope = fixture_rules::activate(&[(definition, &MODAL_X)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let spell = spawn(&mut game, p, definition, Zone::Hand);
    let buried = put(&mut game, p, "Hill Giant", Zone::Graveyard);
    let recover = Action::ChooseMode { mode: 0 };
    let destroy = Action::ChooseMode { mode: 1 };
    let free = Action::AnnounceFree {
        card: spell,
        face: CastFace::Normal,
        flash_surcharge: false,
    };
    put(&mut game, p, "Omniscience", Zone::Battlefield);
    reject(&mut game, free.clone());
    let before = game.snapshot();

    put(
        &mut game,
        p.other(),
        "Hinata, Dawn-Crowned",
        Zone::Battlefield,
    );
    game.state.players[p.index()].mana = [0, 2, 0, 0, 0, 5];
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, recover.clone());
    reject(&mut game, Action::ChooseX { value: 3 });
    act(&mut game, Action::ChooseX { value: 4 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(buried),
        },
    );
    pay(&mut game);
    assert_eq!(game.state.stack.last().unwrap().cast.unwrap().payment[5], 5);
    settle(&mut game);
    assert_eq!(game.object_view(buried).zone, Zone::Hand);

    game.restore(&before).unwrap();
    let enemy = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    act(&mut game, free);
    reject(&mut game, recover);
    act(&mut game, destroy);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
}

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
            Instruction::draw(3),
            Instruction::Skip(1),
            Instruction::draw(2),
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
        &[Instruction::RemoveCountersOfKind {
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
        &[Instruction::AffectBattlefieldGroup {
            group: BattlefieldGroup::YOUR_CREATURES,
            predicates: &[TargetPredicate::HasCounter(CounterKind::PlusOne)],
            effect: BattlefieldGroupEffect::AddCounters {
                kind: CounterKind::PlusOne,
                amount: AmountValue::Fixed(1),
                remember: false,
            },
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
            Instruction::search_required(SearchSpec {
                filter: SearchFilter::Any,
                maximum: 1,
                destination: SearchDestination::Graveyard,
                reveal: false,
                tapped: false,
            }),
            Instruction::IfSearchedCardHasKinds { kinds: 12, skip: 1 },
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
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
