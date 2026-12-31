//! Distinct ways a resolving effect can pause, transfer or hide a selection.
use super::*;
use Instruction::*;
use rustmage_core::cards::authored::one;

pub(super) fn exercise(audit: &mut Audit) {
    dom_black_red::exercise(audit);
    exact_combat_graveyard_arrivals(audit);
    distinct_graveyard_returns(audit);
    private_discards(audit);
    compare_private_discards(audit);
    bounced_permanent_owner_discards(audit);
    count_private_discards(audit);
    inspect_opponent(audit);
    private_hand(audit);
    optional_whole_hand_reveal(audit);
    mixed_zones(audit);
    divide_and_pay(audit);
    order_graveyard_targets(audit);
    move_adventure_and_damage_ally(audit);
    remembered_exile_name_search(audit);
    sacrifice_before_reflexive_target(audit);
    simultaneous_survivors(audit);
    targeted_greatest_power_sacrifice(audit);
    choose_amassed_army(audit);
    choose_a_walker_after_destruction(audit);
    choose_announced_graveyard_targets_to_keep(audit);
    choose_a_hand_card_or_permanent_to_exile(audit);
    return_tapped_permanent(audit);
    keep_a_land_in_a_permanent_type_slot(audit);
}

fn keep_a_land_in_a_permanent_type_slot(audit: &mut Audit) {
    const SWEEP: CardRules = spell(&[SacrificeNonlandsExceptChosenPermanentsByType]);
    let mut t = Deal::new(&["Opt", "Scene of the Crime", "Gingerbrute", "Hill Giant"])
        .rules("Opt", &SWEEP)
        .start(audit);
    let land = t.id("Scene of the Crime");
    let artifact = t.id("Gingerbrute");
    let creature = t.id("Hill Giant");
    t.act(Action::PlayLand { card: land });
    t.resolve("Gingerbrute");
    t.resolve("Hill Giant");
    t.resolve("Opt");

    assert_eq!(t.kind(), K::EffectChoice);
    let land_ref = t.game().object_ref(land);
    let creature_ref = t.game().object_ref(creature);
    for viewer in [P0, P1] {
        let choice = t.game().observe(viewer).effect_choice.unwrap();
        assert!(choice.candidates.contains(&land_ref));
        assert!(!choice.candidates.contains(&creature_ref));
    }
    t.act(Action::ChooseEffectObject { object: land_ref });
    assert_eq!(t.kind(), K::EffectChoice);
    t.act(Action::ChooseEffectObject {
        object: creature_ref,
    });
    let leyline = t.game().object_ref(t.id(STARTER));
    assert_eq!(t.kind(), K::EffectChoice);
    assert_eq!(
        t.game().observe(P1).effect_choice.unwrap().candidates,
        [leyline]
    );
    t.act(Action::ChooseEffectObject { object: leyline });
    assert_eq!(t.game().object_view(artifact).zone, Zone::Graveyard);
    assert_eq!(t.game().object_view(land).zone, Zone::Battlefield);
    assert_eq!(t.game().object_view(creature).zone, Zone::Battlefield);
}

fn choose_amassed_army(audit: &mut Audit) {
    const AMASS: CardRules = spell(&[
        EnsureArmy {
            player: PlayerSet::Controller,
            token: Card::GoblinArmyToken,
        },
        Amass {
            player: PlayerSet::Controller,
            amount: AmountValue::Fixed(2),
            subtype: &["Zombie"],
            remember: true,
        },
        DamageNonArmiesFromAmassedArmy,
    ]);
    let mut t = Deal::new(&["Doubling Season", "Hill Giant", "Opt"])
        .rules("Opt", &AMASS)
        .start(audit);
    t.resolve("Doubling Season");
    t.resolve("Hill Giant");
    t.resolve("Opt");
    assert_eq!(t.kind(), K::EffectChoice);
    assert_eq!(t.game().actor(), Some(P0));
    let [first, second]: [ObjectRef; 2] = t
        .game()
        .legal_actions()
        .into_iter()
        .filter_map(|action| match action {
            Action::ChooseArmy { object } => Some(object),
            _ => None,
        })
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    t.act(Action::ChooseArmy { object: second });
    assert_ne!(t.game().object_view(first.card).zone, Zone::Battlefield);
    let chosen = t.game().object_view(second.card);
    assert_eq!(chosen.counters.plus_one, 4);
    assert!(chosen.has_subtype("Goblin") && chosen.has_subtype("Zombie"));
    assert_eq!(
        t.game().object_view(t.id("Hill Giant")).zone,
        Zone::Graveyard
    );
}

fn return_tapped_permanent(audit: &mut Audit) {
    const RETURN: CardRules = spell(&[Instruction::ChooseObjects {
        kind: EffectChoiceKind::ReturnTappedPermanentToHand,
        players: PlayerSet::Controller,
        filter: SacrificeFilter::LAND,
        amount: AmountValue::Fixed(1),
        optional_skip: None,
    }]);
    let mut t = Deal::new(&["Opt", "Zagoth Triome"])
        .rules("Opt", &RETURN)
        .start(audit);
    let land = t.id("Zagoth Triome");
    t.act(Action::PlayLand { card: land });
    assert!(t.game().object_view(land).tapped);
    t.resolve("Opt");
    assert_eq!(t.kind(), K::EffectChoice);
    let object = t.game().object_ref(land);
    for viewer in [P0, P1] {
        let choice = t.game().observe(viewer).effect_choice.unwrap();
        assert_eq!(choice.kind, EffectChoiceKind::ReturnToHand);
        assert_eq!(choice.candidates, vec![object]);
        assert!(!choice.optional);
    }
    t.act(Action::ChooseEffectObject { object });
    assert_eq!(t.game().object_view(land).zone, Zone::Hand);
}

fn optional_whole_hand_reveal(audit: &mut Audit) {
    const REVEAL: CardRules = spell(&[
        Instruction::may(2),
        RevealHandCheckDistinctManaValues {
            minimum: 6,
            skip: 1,
        },
        LoseGame(PlayerSet::Opponent),
    ]);
    for accept in [false, true] {
        let mut t = Deal::new(&["Opt", "Murder"])
            .rules("Opt", &REVEAL)
            .start(audit);
        t.resolve("Opt");
        assert_eq!(t.kind(), K::EffectOptional);
        let object = t.game().object_ref(t.id("Murder"));
        assert!(!t.game().observe(P1).known_hand.contains(&object));
        t.act(Action::ChooseOptional { accept });
        assert_eq!(t.game().observe(P1).known_hand.contains(&object), accept);
        assert_eq!(t.game().outcome(), None);
    }
}

fn order_graveyard_targets(audit: &mut Audit) {
    const SETUP: CardRules = spell(&[Instruction::mill(PlayerSet::Controller, 2)]);
    const ORDER: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec {
                rule: TargetRule::in_your_graveyard(1),
                min: 0,
                max: usize::MAX,
            }),
            &[PutOwnGraveyardTargetsOnTop, Instruction::draw(1)],
        ),
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Opt", "Shock"])
        .top(&["Bear Cub", "Grizzly Bears"])
        .rules("Opt", &SETUP)
        .rules("Shock", &ORDER)
        .start(audit);
    t.resolve("Opt");
    t.announce("Shock");
    t.target_card("Bear Cub");
    t.target_card("Grizzly Bears");
    t.finish_payment();
    t.pass();
    let cub = t.id("Bear Cub");
    for name in ["Grizzly Bears", "Bear Cub"] {
        assert_eq!(t.kind(), K::EffectChoice);
        assert!(t.game().observe(P1).effect_choice.is_none());
        t.act(Action::ChooseEffectObject {
            object: t.game().object_ref(t.id(name)),
        });
    }
    assert_eq!(t.game().object_view(t.id("Grizzly Bears")).zone, Zone::Hand);
    assert_eq!(t.game().object_view(cub).zone, Zone::Library);
}

fn bounced_permanent_owner_discards(audit: &mut Audit) {
    const BOUNCE: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::NONLAND_PERMANENT),
            &[
                Instruction::RETURN_TO_HAND,
                DiscardTargetOwner(AmountValue::Fixed(1)),
            ],
        ),
        ..CardRules::EMPTY
    };
    const OPPOSING_CREATURE: CardRules = opener(2, 2);
    let mut t = Deal::new(&["Act of Treason", "Opt"])
        .other(&["Bear Cub", "Shock"])
        .rules("Bear Cub", &OPPOSING_CREATURE)
        .rules("Opt", &BOUNCE)
        .start(audit);
    let bear = t.id("Bear Cub");
    let shock = t.id("Shock");
    t.cast("Act of Treason", Some(Target::Card(bear)));
    t.pass();
    assert_eq!(t.game().object_view(bear).controller, P0);

    t.cast("Opt", Some(Target::Card(bear)));
    t.pass();
    assert_eq!(t.kind(), K::EffectDiscard);
    assert_eq!(t.game().actor(), Some(P1));
    assert_eq!(t.game().object_view(bear).zone, Zone::Hand);
    assert!(
        !t.game()
            .observe(P0)
            .objects
            .iter()
            .any(|object| object.id == shock)
    );
    t.act(Action::Discard { card: shock });
    assert_eq!(t.game().object_view(shock).zone, Zone::Graveyard);
    assert_eq!(t.game().object_view(bear).zone, Zone::Hand);
}

fn remembered_exile_name_search(audit: &mut Audit) {
    const SEARCH: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::OPPONENT),
            &[
                RevealTargetHandExileNonlandRemember,
                SearchTargetPlayerForRememberedExileName,
            ],
        ),
        ..CardRules::EMPTY
    };
    let split = "Discovery // Dispersal";
    let mut t = Deal::new(&["Opt"])
        .other(&[split, "Shock"])
        .other_top(&[split])
        .rules("Opt", &SEARCH)
        .start(audit);
    let hand_card = t.game().object_ref(t.id(split));
    t.cast("Opt", Some(Target::Player(P1)));
    t.pass();
    assert_eq!(t.kind(), K::HandCardChoice);
    t.act(Action::ChooseHandCard {
        object: Some(hand_card),
    });

    assert_eq!(t.kind(), K::EffectChoice);
    assert!(t.game().observe(P1).effect_choice.is_none());
    let view = t.game().observe(P0).effect_choice.unwrap();
    let EffectChoiceKind::NamedSearch {
        name, other_name, ..
    } = view.kind
    else {
        panic!("expected recorded split names");
    };
    assert_eq!(name.as_str(), "Discovery");
    assert_eq!(other_name.unwrap().as_str(), "Dispersal");
    let hidden = view
        .inspected_cards
        .unwrap()
        .into_iter()
        .find(|object| object.card == named(split))
        .unwrap()
        .reference;
    t.act(Action::SelectResolutionExile { object: hidden });
    t.act(Action::FinishSearch);
    assert_eq!(t.game().object_view(hidden.card).zone, Zone::Exile);
}

fn move_adventure_and_damage_ally(audit: &mut Audit) {
    const EXILE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
            &[
                RevealTargetHandExileNonland,
                MayPutTargetPlayersExiledAdventureInGraveyard,
            ],
        ),
        ..CardRules::EMPTY
    };
    const DAMAGE: CardRules = spell(&[Instruction::ChooseObjects {
        kind: EffectChoiceKind::DamageChosenPermanent(2),
        players: PlayerSet::Controller,
        filter: SacrificeFilter::CREATURE,
        amount: AmountValue::Fixed(1),
        optional_skip: Some(0),
    }]);
    const ALLY: CardRules = opener(3, 3);
    let enemy = "Questing Druid // Seek the Beast";
    let mut t = Deal::new(&["Hill Giant", "Opt", "Shock"])
        .other(&[enemy])
        .rules("Hill Giant", &ALLY)
        .rules("Opt", &EXILE)
        .rules("Shock", &DAMAGE)
        .start(audit);
    t.cast("Opt", Some(Target::Player(P1)));
    t.pass();
    t.pick(|action| matches!(action, Action::ChooseHandCard { object: Some(_) }));
    assert_eq!(t.kind(), K::EffectChoice);
    t.act(Action::ChooseEffectObject {
        object: t.game().object_ref(t.id(enemy)),
    });
    assert_eq!(t.game().object_view(t.id(enemy)).zone, Zone::Graveyard);
    t.resolve("Shock");
    assert_eq!(t.kind(), K::EffectChoice);
    t.act(Action::ChooseEffectObject {
        object: t.game().object_ref(t.id("Hill Giant")),
    });
    assert_eq!(t.game().object_view(t.id("Hill Giant")).damage, 2);
}

#[test]
fn wheel_choices_are_public_before_either_hand_moves() {
    let mut audit = Audit::default();
    for name in [
        "Raphael's Technique",
        "Step Between Worlds",
        "Turtles in Time",
    ] {
        for accept in [false, true] {
            let hand = [name, "Shock"];
            let mut t = Deal::new(&hand).start(&mut audit);
            t.resolve(name);
            assert_eq!(t.kind(), K::EffectOptional);
            assert_eq!(t.game().actor(), Some(P0));
            t.act(Action::ChooseOptional { accept });
            assert_eq!(t.kind(), K::EffectOptional);
            assert_eq!(t.game().actor(), Some(P1));
            for observer in [P0, P1] {
                assert_eq!(
                    t.game().observe(observer).optional_wheel_choices,
                    Some([Some(accept), None])
                );
            }
            assert_eq!(t.game().object_view(t.id("Shock")).zone, Zone::Hand);
            let old_count = t.game().observe(P0).players[0].hand_count;
            let discard = name == "Raphael's Technique";
            t.act(Action::ChooseOptional {
                accept: !accept && !discard,
            });
            if accept && discard {
                for _ in 0..old_count {
                    t.first(K::EffectDiscard);
                    assert!(t.game().observe(P1).effect_discards.is_empty());
                }
            }
            let view = t.game().observe(P0);
            assert_eq!(view.optional_wheel_choices, None);
            if accept && discard {
                // The short fork-audit decks have only five cards left to draw.
                assert!(t.game().outcome().is_some());
            } else {
                assert_eq!(
                    view.players[0].hand_count,
                    if accept { 7 } else { old_count }
                );
                assert_eq!(t.game().outcome(), None);
            }
        }
    }
}

#[test]
fn whole_hand_discards_keep_the_order_private_across_decision_forks() {
    let mut audit = Audit::default();
    for name in ["Dangerous Wager", "Tolarian Winds"] {
        let mut trial = Deal::new(&[name, "Shock", "Opt"]).start(&mut audit);
        trial.resolve(name);
        let count = trial.game().observe(P0).players[0].hand_count;
        assert!(count >= 2);
        let shock = trial.id("Shock");
        trial.act(Action::Discard { card: shock });
        assert_eq!(trial.game().object_view(shock).zone, Zone::Hand);
        assert!(
            trial
                .game()
                .observe(P1)
                .objects
                .iter()
                .all(|object| object.id != shock)
        );
        for _ in 1..count {
            trial.first(K::EffectDiscard);
        }
        assert_eq!(trial.game().object_view(shock).zone, Zone::Graveyard);
        assert_eq!(
            trial.game().observe(P0).players[0].hand_count,
            if name == "Dangerous Wager" { 2 } else { count }
        );
    }
}

#[test]
fn one_card_optional_discards_use_the_same_private_choice() {
    let mut audit = Audit::default();
    for (name, draws) in [
        ("Keldon Raider", 1),
        ("Discerning Peddler", 1),
        ("Fissure Wizard", 1),
        ("Viashino Racketeer", 1),
        ("Big Wheel", 1),
        ("Bitter Reunion", 2),
        ("Melded Moxite", 2),
    ] {
        let hand = [name, "Shock"];
        let mut trial = Deal::new(&hand)
            .top(&["Island", "Forest"])
            .start(&mut audit);
        trial.resolve(name);
        trial.pass();
        assert_eq!(trial.kind(), K::EffectChoice, "{name}");
        let choice = trial.game().observe(P0).effect_choice.unwrap();
        assert_eq!(choice.kind, EffectChoiceKind::Discard);
        assert!(choice.optional);
        assert_eq!(choice.amount, 1, "{name}");
        assert_eq!(choice.required, [1, 0], "{name}");
        assert!(trial.game().observe(P1).effect_choice.is_none());
        let card = trial.id("Shock");
        let before = trial.game().observe(P0).players[0].library_count;
        assert!(
            trial
                .game()
                .legal_actions()
                .contains(&Action::DeclineEffectPayment)
        );
        trial.act(Action::Discard { card });
        assert_eq!(trial.game().object_view(card).zone, Zone::Graveyard);
        assert_eq!(
            trial.game().observe(P0).players[0].library_count,
            before - draws
        );
    }
}

fn private_discards(audit: &mut Audit) {
    const BOTH: CardRules = spell(&[Instruction::DiscardThenDraw {
        players: PlayerSet::Each,
        count: DiscardCount::Any,
        bonus: 0,
    }]);
    const PAYMENT: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
            &[Instruction::SacrificeDiscardOrLoseLife {
                player: PlayerSet::Targeted,
                repetitions: AmountValue::Fixed(1),
                life: 3,
                exclude_target: false,
            }],
        ),
        ..CardRules::EMPTY
    };
    const BODY: CardRules = opener(3, 3);
    let mut t = Deal::new(&["Opt", "Shock", "Bear Cub"])
        .other(&["Hill Giant", "Divination"])
        .rules("Hill Giant", &BODY)
        .rules("Opt", &BOTH)
        .rules("Shock", &PAYMENT)
        .start(audit);
    t.resolve("Opt");
    let cards = [t.id("Bear Cub"), t.id("Divination")];
    for (seat, card) in [P0, P1].into_iter().zip(cards) {
        assert_eq!(t.kind(), K::EffectChoice);
        assert_eq!(t.game().actor(), Some(seat));
        let view = t.game().observe(seat).effect_choice.unwrap();
        assert_eq!(view.kind, EffectChoiceKind::Discard);
        assert!(view.selected[seat.other().index()].is_empty());
        assert!(t.game().observe(seat.other()).effect_choice.is_none());
        t.act(Action::Discard { card });
        // The cards move together only after both players finish.
        assert!(
            cards
                .iter()
                .all(|&id| t.game().object_view(id).zone == Zone::Hand)
        );
        t.act(Action::DeclineEffectPayment);
    }
    assert!(
        cards
            .iter()
            .all(|&id| t.game().object_view(id).zone == Zone::Graveyard)
    );

    // A private payment can combine public and hidden alternatives.
    t.cast("Shock", Some(Target::Player(P1)));
    t.pass();
    assert_eq!(t.game().actor(), Some(P1));
    assert_eq!(t.kind(), K::EffectChoice);
    assert!(t.game().observe(P0).effect_choice.is_none());
    assert!(
        t.game()
            .legal_actions()
            .iter()
            .any(|a| matches!(a, Action::Discard { .. }))
    );
    t.pick(|a| matches!(a, Action::Sacrifice { .. }));
}

fn compare_private_discards(audit: &mut Audit) {
    const COMPARE: CardRules = spell(&[
        Discard {
            players: PlayerSet::Each,
            amount: DiscardAmount::Cards(AmountValue::Fixed(1)),
            remember: Some(DiscardResult::SharedKinds),
        },
        IfDiscardedKinds {
            kinds: u16::MAX,
            skip: 1,
        },
        Instruction::gain_life(1),
    ]);
    let mut t = Deal::new(&["Opt", "Bear Cub", "Shock"])
        .other(&["Hill Giant", "Divination"])
        .rules("Opt", &COMPARE)
        .start(audit);
    t.resolve("Opt");
    let first = t.id("Bear Cub");
    let second = t.id("Hill Giant");
    assert_eq!(t.kind(), K::EffectDiscard);
    t.act(Action::Discard { card: first });
    assert_eq!(t.game().actor(), Some(P1));
    assert!(t.game().observe(P1).effect_discards.is_empty());
    assert_eq!(t.game().object_view(first).zone, Zone::Hand);
    t.act(Action::Discard { card: second });
    assert_eq!(t.game().observe(P0).players[0].life, 21);
}

fn count_private_discards(audit: &mut Audit) {
    const COUNT: CardRules = spell(&[
        DiscardAnyRememberCount(PlayerSet::Controller),
        Instruction::add_turn_mana(ManaUnit::Colored(ChoiceColor::Red), AmountValue::MovedCount),
    ]);
    let mut t = Deal::new(&["Opt", "Bear Cub", "Shock"])
        .rules("Opt", &COUNT)
        .start(audit);
    t.resolve("Opt");
    let card = t.id("Bear Cub");
    let object = t.game().object_ref(card);
    t.act(Action::Discard { card });
    assert!(t.game().observe(P1).effect_choice.is_none());
    assert_eq!(
        t.game().observe(P0).effect_choice.unwrap().selected[0],
        [object]
    );
    assert_eq!(t.game().object_view(card).zone, Zone::Hand);
    t.act(Action::DeclineEffectPayment);
    assert_eq!(t.game().object_view(card).zone, Zone::Graveyard);
    assert!(
        t.game().observe(P0).mana_lots.iter().any(|lot| {
            lot.retention == ManaRetention::Turn && lot.amounts == [0, 0, 0, 1, 0, 0]
        })
    );
}

fn inspect_opponent(audit: &mut Audit) {
    let mut t = Deal::new(&["Ancient Vendetta"])
        .other(&["Shock"])
        .start(audit);
    t.cast("Ancient Vendetta", Some(Target::Player(P1)));
    t.pass();
    t.act(Action::ChooseEntryValue {
        value: EntryChoiceValue::CardName(rustmage::CardName::from_name("Island").unwrap()),
    });
    for zone in [Zone::Hand, Zone::Library] {
        assert_eq!(t.kind(), K::EffectChoice);
        assert!(t.game().observe(P1).effect_choice.is_none());
        let view = t.game().observe(P0).effect_choice.unwrap();
        let inspected = view.inspected_cards.unwrap();
        assert!(inspected.iter().any(|c| c.card == Card::Shock));
        let object = inspected
            .iter()
            .find(|c| c.card == Card::Island && c.zone == zone)
            .unwrap()
            .reference;
        t.act(Action::SelectResolutionExile { object });
    }
    t.act(Action::FinishSearch);
    assert!(t.game().observe(P0).effect_choice.is_none());
    t.act(Action::Pass);
}

fn private_hand(audit: &mut Audit) {
    const PAIR: CardRules = spell(&[PutHandCreatureAndLand]);
    let wheel = "Valakut Awakening // Valakut Stoneforge";
    let mut t = Deal::new(&["Opt", wheel, "Bear Cub", "Hill Giant"])
        .rules("Opt", &PAIR)
        .start(audit);
    t.resolve("Opt");
    let creature = t.id("Bear Cub");
    t.act(Action::PutHandPermanent {
        object: t.game().object_ref(creature),
    });
    assert_eq!(t.kind(), K::EffectChoice);
    assert!(t.game().observe(P1).effect_choice.is_none());
    assert_eq!(t.game().object_view(creature).zone, Zone::Hand);
    t.act(Action::FinishHandSelection);
    assert_eq!(t.game().object_view(creature).zone, Zone::Battlefield);

    t.resolve(wheel);
    for name in ["Hill Giant", "Forest"] {
        assert_eq!(t.kind(), K::EffectChoice);
        assert!(t.game().observe(P1).effect_choice.is_none());
        t.act(Action::BottomHandCard {
            object: t.game().object_ref(t.id(name)),
        });
    }
    t.act(Action::FinishEffectChoice);
    assert_eq!(t.game().observe(P0).players[0].cards_drawn_this_turn, 3);
}

fn mixed_zones(audit: &mut Audit) {
    const LANDS: CardRules = spell(&[PutLandCards {
        maximum: AmountValue::Fixed(3),
        tapped: true,
    }]);
    let mut t = Deal::new(&["Unseal the Necropolis", "Opt"])
        .top(&["Bear Cub", "Grizzly Bears", "Plains"])
        .rules("Opt", &LANDS)
        .start(audit);
    t.resolve("Unseal the Necropolis");
    t.pick(|a| matches!(a, Action::SelectGraveyardReturn { .. }));
    t.act(Action::FinishGraveyardReturn);

    t.resolve("Opt");
    let hidden = t.game().object_ref(t.id("Forest"));
    let public = t.game().object_ref(t.id("Plains"));
    t.act(Action::SelectLand { object: hidden });
    let other = t.game().observe(P1).effect_choice.unwrap();
    assert!(other.selected[0].is_empty());
    assert_eq!(other.candidates, [public]);
    t.act(Action::SelectLand { object: public });
    assert_eq!(
        t.game().observe(P1).effect_choice.unwrap().selected[0],
        [public]
    );
    t.act(Action::FinishLandSelection);
}

fn divide_and_pay(audit: &mut Audit) {
    const BODY: CardRules = opener(2, 2);
    const DIVIDE: CardRules = spell(&[
        Instruction::ChooseObjects {
            kind: EffectChoiceKind::CounterDistribution {
                kind: CounterKind::PlusOne,
                filter: BattlefieldFilter::YOUR_CREATURE,
            },
            players: PlayerSet::Controller,
            filter: SacrificeFilter::ANY,
            amount: AmountValue::Fixed(2),
            optional_skip: Some(0),
        },
        MayRemoveCounterFromControlledPermanent {
            bearer_kinds: 1,
            skip: 1,
        },
        Instruction::gain_life(1),
    ]);
    let mut t = Deal::new(&[
        "Opt",
        "Hill Giant",
        "Bear Cub",
        "Spry and Mighty",
        "Winnowing",
    ])
    .other(&["Grizzly Bears"])
    .rules("Opt", &DIVIDE)
    .rules("Hill Giant", &BODY)
    .rules("Bear Cub", &BODY)
    .rules("Grizzly Bears", &BODY)
    .start(audit);
    t.resolve("Opt");
    let object = t.game().object_ref(t.id("Bear Cub"));
    for first in [true, false] {
        assert_eq!(t.kind(), K::EffectChoice);
        assert_eq!(
            t.game()
                .legal_actions()
                .contains(&Action::ChooseOptional { accept: false }),
            first
        );
        t.act(Action::ChooseEffectObject { object });
    }
    assert_eq!(t.game().counter_count(object.card, CounterKind::PlusOne), 2);
    assert!(
        t.game()
            .legal_actions()
            .contains(&Action::DeclineEffectPayment)
    );
    t.act(Action::ChooseCreatureCounterCost {
        object,
        counter: CounterKind::PlusOne,
    });
    assert_eq!(t.game().counter_count(object.card, CounterKind::PlusOne), 1);
    assert_eq!(t.game().observe(P0).players[0].life, 21);
    t.resolve("Spry and Mighty");
    for _ in 0..2 {
        t.pick(|a| matches!(a, Action::ChoosePowerDifferenceCreature { .. }));
    }
    t.resolve("Winnowing");
    // The same player chooses an anchor for both sides.
    for _ in 0..2 {
        assert_eq!(t.game().actor(), Some(P0));
        t.pick(|a| matches!(a, Action::ChooseSharedCreature { .. }));
    }
}

fn sacrifice_before_reflexive_target(audit: &mut Audit) {
    const SOURCE: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        triggers: &[
            TriggeredAbility {
                condition: TriggerCondition::SelfEnters,
                targets: TargetPlan::NONE,
                program: &[
                    const { Instruction::may_sacrifice(SacrificeFilter::OTHER_CREATURE, 1) },
                    Instruction::Reflexive { ability: 1 },
                ],
            },
            TriggeredAbility {
                condition: TriggerCondition::Reflexive,
                targets: TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
                program: &[Instruction::damage(2)],
            },
        ],
        ..CardRules::EMPTY
    };
    const ALLY: CardRules = opener(3, 3);

    let mut t = Deal::new(&["Grizzly Bears", "Hill Giant"])
        .rules("Grizzly Bears", &SOURCE)
        .rules("Hill Giant", &ALLY)
        .start(audit);
    t.resolve("Grizzly Bears");
    t.pass();
    assert_eq!(t.kind(), K::EffectChoice);
    let ally = t.id("Hill Giant");
    let public = t.game().observe(P1).effect_choice.unwrap();
    assert!(public.optional);
    assert_eq!(public.candidates, [t.game().object_ref(ally)]);
    t.act(Action::Sacrifice {
        object: t.game().object_ref(ally),
    });
    assert_eq!(t.game().object_view(ally).zone, Zone::Graveyard);
    assert_eq!(t.kind(), K::Targets);
    t.act(Action::ChooseTarget {
        target: Target::Player(P1),
    });
    t.pass();
    assert_eq!(t.game().state.players[P1.index()].life, 18);
}

fn distinct_graveyard_returns(audit: &mut Audit) {
    const MILL: CardRules = spell(&[Instruction::mill(PlayerSet::Controller, 2)]);
    const RETURNS: CardRules = spell(&[
        ChooseGraveyardCreatureReturnRememberChoice,
        ReturnAnotherGraveyardCreatureToHand,
    ]);
    struct Prevent;
    impl Drop for Prevent {
        fn drop(&mut self) {
            zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|rule| rule.set(None));
        }
    }
    let mut t = Deal::new(&["Opt", "Shock"])
        .top(&["Grizzly Bears", "Bear Cub"])
        .rules("Opt", &MILL)
        .rules("Shock", &RETURNS)
        .start(audit);
    t.resolve("Opt");
    let first = t.id("Grizzly Bears");
    let second = t.id("Bear Cub");
    let exact = t.game().object_ref(first);
    let _prevent = Prevent;
    zone_replacements::TEST_PREVENT_ZONE_MOVE.with(|rule| rule.set(Some(exact)));
    t.resolve("Shock");
    assert_eq!(t.kind(), K::EffectChoice);
    let choose_first = Action::SelectGraveyardReturn { object: exact };
    t.act(choose_first.clone());
    assert_eq!(t.kind(), K::EffectChoice);
    assert_eq!(t.game().object_ref(first), exact);
    t.reject(choose_first);
    t.act(Action::SelectGraveyardReturn {
        object: t.game().object_ref(second),
    });
    assert_eq!(t.game().object_view(first).zone, Zone::Graveyard);
    assert_eq!(t.game().object_view(second).zone, Zone::Hand);
}

fn choose_a_walker_after_destruction(audit: &mut Audit) {
    const SPELL: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec {
                rule: TargetRule::your_permanent(PLANESWALKER_KIND),
                min: 0,
                max: usize::MAX,
            }),
            &[
                DestroyCounted {
                    kinds: PLANESWALKER_KIND,
                },
                ChooseControlledPermanentForCounters {
                    filter: SacrificeFilter {
                        kinds: PLANESWALKER_KIND,
                        ..SacrificeFilter::ANY
                    },
                    kind: CounterKind::Loyalty,
                    amount: AmountValue::Multiple {
                        value: &AmountValue::MovedCount,
                        factor: 2,
                    },
                },
            ],
        ),
        ..CardRules::EMPTY
    };
    let destroyed = "Chandra, Flame's Fury";
    let candidate = "Ajani, Strength of the Pride";
    let untouched = "Vivien, Arkbow Ranger";
    let mut t = Deal::new(&["Opt", destroyed, candidate, untouched])
        .rules("Opt", &SPELL)
        .start(audit);
    t.resolve(destroyed);
    t.resolve(candidate);
    t.resolve(untouched);
    let chosen = t.id(candidate);
    let other = t.id(untouched);
    let before = t.game().object_view(chosen).counters.loyalty;
    let other_before = t.game().object_view(other).counters.loyalty;
    t.cast("Opt", Some(t.target(destroyed)));
    t.pass();
    assert_eq!(t.kind(), K::EffectChoice);
    assert_eq!(t.game().object_view(t.id(destroyed)).zone, Zone::Graveyard);
    t.act(Action::ChooseEffectObject {
        object: t.game().object_ref(chosen),
    });
    assert_eq!(t.game().object_view(chosen).counters.loyalty, before + 2);
    assert_eq!(t.game().object_view(other).counters.loyalty, other_before);
}

fn simultaneous_survivors(audit: &mut Audit) {
    const SWEEP: CardRules = spell(&[
        SacrificePermanentsExceptEachPlayersChoice(1 | PLANESWALKER_KIND),
        ProhibitSpellKindsUntilEndOfNextTurn(1 | PLANESWALKER_KIND),
    ]);
    const OPEN_CREATURE: CardRules = opener(2, 2);
    let mut t = Deal::new(&["Opt", "Bear Cub"])
        .other(&["Grizzly Bears"])
        .rules("Opt", &SWEEP)
        .rules("Grizzly Bears", &OPEN_CREATURE)
        .start(audit);
    t.resolve("Bear Cub");
    t.resolve("Opt");
    let first = t.game().object_ref(t.id("Bear Cub"));
    let second = t.game().object_ref(t.id("Grizzly Bears"));
    assert_eq!(t.kind(), K::EffectChoice);
    assert_eq!(t.game().semantic_actor(), Some(P0));
    t.act(Action::ChooseEffectObject { object: first });
    assert_eq!(t.game().semantic_actor(), Some(P1));
    assert_eq!(
        t.game().observe(P1).effect_choice.unwrap().selected[P0.index()],
        vec![first]
    );
    t.act(Action::ChooseEffectObject { object: second });
    assert_eq!(t.kind(), K::Priority);
    assert_eq!(t.game().prohibited_spell_kinds(P0), 1 | PLANESWALKER_KIND);
    t.act(Action::Pass);
}

fn targeted_greatest_power_sacrifice(audit: &mut Audit) {
    const SACRIFICE: CardRules = CardRules {
        effect: Effect::Spell(
            one(TargetRule::PLAYER),
            &[
                Instruction::SacrificeGreatestPower(PlayerSet::Targeted),
                Instruction::GainLife(PlayerSet::Controller, AmountValue::SacrificedPower),
            ],
        ),
        ..CardRules::EMPTY
    };
    const OPEN_CREATURE: CardRules = opener(3, 3);
    let mut t = Deal::new(&["Shock"])
        .other(&["Bear Cub", "Grizzly Bears"])
        .rules("Shock", &SACRIFICE)
        .rules("Bear Cub", &OPEN_CREATURE)
        .rules("Grizzly Bears", &OPEN_CREATURE)
        .start(audit);
    let chosen = t.id("Bear Cub");
    let other = t.id("Grizzly Bears");
    let life = t.game().observe(P0).players[P0.index()].life;
    t.cast("Shock", Some(Target::Player(P1)));
    t.pass();
    assert_eq!(t.kind(), K::EffectChoice);
    assert_eq!(t.game().semantic_actor(), Some(P1));
    t.act(Action::Sacrifice {
        object: t.game().object_ref(chosen),
    });
    assert_eq!(t.game().object_view(chosen).zone, Zone::Graveyard);
    assert_eq!(t.game().object_view(other).zone, Zone::Battlefield);
    assert_eq!(t.game().observe(P0).players[P0.index()].life, life + 3);
}

fn choose_announced_graveyard_targets_to_keep(audit: &mut Audit) {
    const SEED: CardRules = spell(&[Instruction::mill(PlayerSet::Controller, 3)]);
    const RETURN: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec {
                rule: TargetRule::in_your_graveyard(0),
                min: 0,
                max: 4,
            }),
            &[
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::ReturnUnchosenGraveyardTargetsToHand { group: 0 },
                    players: PlayerSet::Opponent,
                    filter: SacrificeFilter::ANY,
                    amount: AmountValue::Fixed(2),
                    optional_skip: None,
                },
                ExileResolvingSpell,
            ],
        ),
        ..CardRules::EMPTY
    };
    let names = ["Bear Cub", "Grizzly Bears", "Hill Giant"];
    let mut t = Deal::new(&["Opt", "Shock"])
        .top(&names)
        .rules("Opt", &SEED)
        .rules("Shock", &RETURN)
        .start(audit);
    t.resolve("Opt");
    t.announce("Shock");
    for name in names {
        t.target_card(name);
    }
    t.finish_payment();
    t.pass();
    assert_eq!(t.kind(), K::EffectChoice);
    assert_eq!(t.game().actor(), Some(P1));
    let [first, second, returned] = names.map(|name| t.game().object_ref(t.id(name)));
    assert_eq!(
        t.game().observe(P0).effect_choice.unwrap().candidates.len(),
        3
    );
    t.act(Action::ChooseEffectObject { object: second });
    assert_eq!(t.game().object_view(first.card).zone, Zone::Graveyard);
    t.act(Action::ChooseEffectObject { object: first });
    assert_eq!(t.game().object_view(second.card).zone, Zone::Graveyard);
    assert_eq!(t.game().object_view(returned.card).zone, Zone::Hand);
    assert_eq!(t.game().object_view(t.id("Shock")).zone, Zone::Exile);
}

fn choose_a_hand_card_or_permanent_to_exile(audit: &mut Audit) {
    const WALKER: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(1),
                ..ActivationCost::ZERO
            },
            sorcery: true,
            ..ability(&[
                Instruction::draw(1),
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::ExileFromHandOrControlledPermanent,
                    players: PlayerSet::Opponent,
                    filter: SacrificeFilter::ANY,
                    amount: AmountValue::Fixed(1),
                    optional_skip: None,
                },
            ])
        }],
        extras: &CardExtras {
            starting_loyalty: 4,
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    const PERMANENT: CardRules = CardRules {
        effect: Effect::Permanent,
        extras: &CardExtras {
            opening_hand_battlefield: true,
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let name = "Chandra, Awakened Inferno";
    for chosen in ["Bear Cub", "Short Bow"] {
        let mut t = Deal::new(&[name])
            .other(&["Bear Cub", "Short Bow"])
            .rules(name, &WALKER)
            .rules("Short Bow", &PERMANENT)
            .start(audit);
        t.resolve(name);
        t.announce_ability(name, 0);
        t.finish_payment();
        t.pass();
        assert_eq!(t.kind(), K::EffectChoice);
        assert_eq!(t.game().actor(), Some(P1));
        let private = t.game().object_ref(t.id("Bear Cub"));
        let public = t.game().object_ref(t.id("Short Bow"));
        let chooser = t.game().observe(P1).effect_choice.unwrap();
        assert!(chooser.candidates.contains(&private));
        assert!(chooser.candidates.contains(&public));
        assert_eq!(
            t.game().observe(P0).effect_choice.unwrap().candidates,
            [public]
        );
        let object = t.game().object_ref(t.id(chosen));
        t.act(Action::ChooseEffectObject { object });
        assert!(
            t.game()
                .observe(P0)
                .objects
                .iter()
                .any(|card| card.id == object.card && card.zone == Zone::Exile)
        );
    }
}

fn exact_combat_graveyard_arrivals(audit: &mut Audit) {
    const TARGETS: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
        base: &TargetRule::in_your_graveyard(1 | PLANESWALKER_KIND),
        predicate: &TargetPredicate::NotPutInGraveyardThisCombat,
    }));
    const DONOR: CardRules = CardRules {
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SourceCombatDamagePlayerOrPlaneswalker,
            targets: TARGETS,
            program: &[Instruction::RETURN_TO_HAND],
        }],
        ..opener(5, 4)
    };
    const MILL_ONE: CardRules = spell(&[Instruction::mill(PlayerSet::Controller, 1)]);
    let mut t = Deal::new(&["Opt", "Giant Growth", "Hill Giant"])
        .rules("Opt", &MILL_ONE)
        .rules("Giant Growth", &MILL_ONE)
        .rules("Hill Giant", &DONOR)
        .top(&["Bear Cub", "Grizzly Bears", "Forest"])
        .start(audit);
    let forest = t.id("Forest");
    t.act(Action::PlayLand { card: forest });
    t.resolve("Opt");
    t.pass();
    assert_eq!(t.game().state.step, Step::BeginCombat);
    t.act(Action::TapMana { card: forest });
    t.resolve("Giant Growth");
    t.until(K::Attackers);
    t.act(Action::Attack {
        card: t.id("Hill Giant"),
    });
    t.act(Action::FinishAttackers);
    t.until(K::Targets);
    let earlier = Action::ChooseTarget {
        target: t.target("Bear Cub"),
    };
    let fresh = Action::ChooseTarget {
        target: t.target("Grizzly Bears"),
    };
    assert!(!t.game().legal_actions().contains(&fresh));
    t.act(earlier);
}
