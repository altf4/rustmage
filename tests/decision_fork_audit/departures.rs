use super::*;
use Instruction::*;

const BODY: CardRules = opener(3, 3);

pub(super) fn exercise(audit: &mut Audit) {
    private_library_return_association(audit);
    order_deaths_after_a_registered_sweep(audit);
    targeted_player_exiles_from_their_own_graveyard(audit);
    {
        // Venture Deeper puts the full-size creature into our graveyard. The
        // small prototype is the spell that qualifies for the finality grant.
        let mut t = Deal::new(&["Leonardo, Sewer Samurai", "Merfolk Secretkeeper"])
            .top(&["Goring Warplow"])
            .start(audit);
        t.resolve("Leonardo, Sewer Samurai");
        t.act(Action::AnnounceAdventure {
            card: t.id("Merfolk Secretkeeper"),
        });
        t.act(Action::ChooseTarget {
            target: Target::Player(P0),
        });
        if t.game().legal_actions().contains(&Action::FinishTargets) {
            t.act(Action::FinishTargets);
        }
        t.pay();
        t.pass();
        let warplow = t.id("Goring Warplow");
        t.pick(|a| {
            matches!(
                a,
                Action::AnnounceGraveyardFace {
                    face: CastFace::Prototype,
                    origin: PaidCastOrigin::GraveyardFinality,
                    ..
                }
            )
        });
        t.pay();
        t.pass();
        assert_eq!(t.game().counter_count(warplow, CounterKind::Finality), 1);
    }
    {
        const MILL: CardRules = spell(&[Mill(PlayerSet::Controller, MillAmount::Fixed(1))]);
        let mut t = Deal::new(&["Opt", "Grizzly Bears"])
            .rules("Opt", &MILL)
            .rules("Grizzly Bears", &BODY)
            .top(&["Federation Resupply"])
            .start(audit);
        t.resolve("Opt");
        t.pick(|a| matches!(a, Action::AnnounceBeamMeUp { .. }));
        t.finish_payment();
    }
    {
        const TAP: CardRules = CardRules {
            activated: &[ActivatedAbility {
                cost: ActivationCost {
                    tap: true,
                    ..ActivationCost::ZERO
                },
                ..ability(&[Instruction::AddMana(ManaProduction::Fixed([
                    0, 0, 0, 0, 1, 0,
                ]))])
            }],
            ..BODY
        };
        let mut t = Deal::new(&["Scarlet Spider, Ben Reilly", "Grizzly Bears"])
            .rules("Grizzly Bears", &TAP)
            .start(audit);
        t.pick(|a| matches!(a, Action::ActivateMana { .. }));
        t.pick(|a| matches!(a, Action::AnnounceWebSlinging { .. }));
        t.finish_payment();
        t.pass();
    }
    {
        const MILL: CardRules = spell(&[Mill(PlayerSet::Controller, MillAmount::Fixed(1))]);
        let mut t = Deal::new(&["Serra Paragon", "Opt", "Grizzly Bears", "Plains"])
            .rules("Opt", &MILL)
            .rules("Grizzly Bears", &BODY)
            .top(&["Leonardo, Cutting Edge"])
            .start(audit);
        t.resolve("Serra Paragon");
        t.resolve("Opt");
        t.land("Plains");
        t.until(K::Attackers);
        t.act(Action::Attack {
            card: t.id("Grizzly Bears"),
        });
        t.act(Action::FinishAttackers);
        t.until(K::Blockers);
        t.act(Action::FinishBlockers);
        t.act(Action::TapMana {
            card: t.id("Plains"),
        });
        t.pick(|a| {
            matches!(
                a,
                Action::AnnounceSneak {
                    permission: Some(_),
                    ..
                }
            )
        });
        t.finish_payment();
        t.pass();
        assert_eq!(t.game().observe(P0).source_play_uses.len(), 1);
    }

    optional_sacrifice(audit);
    sneak(audit);
    defenders(audit);
}

fn sneak(audit: &mut Audit) {
    const SNEAK: CardRules = CardRules {
        effect: Effect::Creature(4, 4),
        extras: &CardExtras {
            sneak_cost: Some(ManaCost {
                generic: 2,
                ..ManaCost::ZERO
            }),
            additional_cost: Some(AdditionalCost {
                kind: EffectChoiceKind::Sacrifice,
                filter: SacrificeFilter {
                    artifact_enchantment_or_token: false,
                    keywords: Keywords::NONE,
                    source_only: false,
                    kinds: 1,
                    nonland: false,
                    other: false,
                    tokens: None,
                    subtype: None,
                },
            }),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Bear Cub", "Grizzly Bears", "Hill Giant"])
        .rules("Bear Cub", &BODY)
        .rules("Grizzly Bears", &BODY)
        .rules("Hill Giant", &SNEAK)
        .begin(audit);
    t.open();
    t.until(K::Attackers);
    t.act(Action::Attack {
        card: t.id("Grizzly Bears"),
    });
    t.act(Action::FinishAttackers);
    t.until(K::Blockers);
    t.act(Action::FinishBlockers);
    t.mana();
    t.pick(|a| matches!(a, Action::AnnounceSneak { .. }));
    t.finish_payment();
}

fn defenders(audit: &mut Audit) {
    const WALKER: CardRules = CardRules {
        effect: Effect::Permanent,
        extras: &CardExtras {
            opening_hand_battlefield: true,
            starting_loyalty: 5,
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    const ATTACKER: CardRules = CardRules {
        triggers: &[
            TriggeredAbility {
                condition: TriggerCondition::SelfAttacks,
                targets: TargetPlan::NONE,
                program: &[GainLife(PlayerSet::Controller, 1)],
            },
            TriggeredAbility {
                condition: TriggerCondition::SelfAttacks,
                targets: TargetPlan::NONE,
                program: &[
                    Mobilize {
                        token: Card::DrakeToken,
                        amount: AmountValue::Fixed(1),
                    },
                    PutHandCreatureAttacking {
                        maximum: AmountValue::Fixed(2),
                    },
                ],
            },
        ],
        ..BODY
    };
    const BLINK: CardRules = on_creature(&[BlinkAttacking]);
    let mut t = Deal::new(&["Grizzly Bears", "Bear Cub", "Opt"])
        .other(&["The Eternal Wanderer"])
        .rules("The Eternal Wanderer", &WALKER)
        .rules("Grizzly Bears", &ATTACKER)
        .rules("Opt", &BLINK)
        .begin(audit);
    t.open();
    t.until(K::Attackers);
    t.act(Action::Attack {
        card: t.id("Grizzly Bears"),
    });
    t.act(Action::FinishAttackers);
    t.first(K::OrderTriggers);
    t.until(K::Mobilize);
    t.first(K::Mobilize);
    t.pick(|a| matches!(a, Action::PutHandCreature { .. }));
    t.first(K::HandDefender);
    t.mana();
    t.cast("Opt", Some(t.target("Bear Cub")));
    t.pass();
    t.first(K::EntryAttackingDefender);
}

fn optional_sacrifice(audit: &mut Audit) {
    const OFFER: CardRules = spell(&[
        ChooseObjects {
            kind: EffectChoiceKind::SacrificeAsCost,
            players: PlayerSet::Controller,
            filter: SacrificeFilter {
                keywords: Keywords::NONE,
                source_only: false,
                kinds: 16,
                nonland: false,
                other: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
            amount: 2,
            optional_skip: Some(1),
        },
        GainLife(PlayerSet::Controller, 2),
    ]);
    let mut t = Deal::new(&["Short Bow", "Swiftfoot Boots", "Opt", "Shock"])
        .rules("Opt", &OFFER)
        .rules("Shock", &OFFER)
        .start(audit);
    t.resolve("Short Bow");
    t.resolve("Swiftfoot Boots");
    let bow = t.game().object_ref(t.id("Short Bow"));
    let boots = t.game().object_ref(t.id("Swiftfoot Boots"));
    let life = t.game().state.players[0].life;
    for name in ["Opt", "Shock"] {
        t.resolve(name);
        assert_eq!(t.kind(), K::EffectChoice);
        t.act(Action::Sacrifice { object: bow });
        assert_eq!(t.kind(), K::EffectChoice);
        assert!(t.game().on_battlefield(bow.card));
        if name == "Opt" {
            t.act(Action::DeclineEffectPayment);
            assert!(t.game().on_battlefield(bow.card));
            assert_eq!(t.game().state.players[0].life, life);
        } else {
            t.act(Action::Sacrifice { object: boots });
            for object in [bow, boots] {
                assert_eq!(t.game().object_view(object.card).zone, Zone::Graveyard);
            }
            assert_eq!(t.game().state.players[0].life, life + 2);
        }
    }
}

#[test]
fn a_public_random_trigger_survives_reconstruction_with_new_future_randomness() {
    const fn mode(text: &'static str, program: &'static [Instruction]) -> SpellMode {
        SpellMode {
            text,
            targets: TargetPlan::NONE,
            program,
        }
    }
    const ENTRY: CardRules = CardRules {
        effect: Effect::Creature(1, 1),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[ModalRandom(&[
                mode("One", &[GainLife(PlayerSet::Controller, 1)]),
                mode("Two", &[GainLife(PlayerSet::Controller, 2)]),
                mode("Three", &[GainLife(PlayerSet::Controller, 3)]),
            ])],
        }],
        ..CardRules::EMPTY
    };
    let creature = named("Llanowar Elves");
    let _rules = fixture_rules::activate(&[(creature, &ENTRY)]);
    let (mut host, decks, mut opponent) = before_opening_payment(creature);
    host.apply(
        P0,
        Action::PayCosts {
            payment: [0, 0, 0, 0, 1, 0],
        },
    )
    .unwrap();

    // At the last decision before entry, the three simulation seeds select
    // different modes. Restoring a branch must replay its own roll.
    let before = host.search_position(P0, host.game().revision()).unwrap();
    for (seed, expected) in [(3, 0u16), (0, 1), (1, 2)] {
        let mut world = SearchGame::from_hypothesis(
            &before,
            Hypothesis::new(decks.clone(), 41, opponent.clone()),
            seed,
        )
        .unwrap();
        world.apply(P0, Action::Pass).unwrap();
        let saved = world.snapshot();
        world.apply(P1, Action::Pass).unwrap();
        assert_eq!(world.game().observe(P0).stack[0].mode, Some(expected));
        let rolled = world.snapshot();
        world.restore(&saved).unwrap();
        let index = world
            .game()
            .legal_actions()
            .iter()
            .position(|a| *a == Action::Pass)
            .unwrap();
        world
            .apply_index(P1, world.game().revision(), index)
            .unwrap();
        assert_eq!(world.snapshot(), rolled);
    }

    // Once the roll is public it belongs to the historical stream. A changed
    // simulation seed must not change the mode or the life gained.
    host.apply(P0, Action::Pass).unwrap();
    host.apply(P1, Action::Pass).unwrap();
    opponent.push(Action::Pass);
    let chosen = host.game().observe(P0).stack[0].mode.unwrap();
    let after = host.search_position(P0, host.game().revision()).unwrap();
    for seed in [0, 1, 3] {
        let mut world = SearchGame::from_hypothesis(
            &after,
            Hypothesis::new(decks.clone(), 41, opponent.clone()),
            seed,
        )
        .unwrap();
        for viewer in [P0, P1] {
            assert_eq!(world.game().observe(viewer).stack[0].mode, Some(chosen));
        }
        world.apply(P0, Action::Pass).unwrap();
        world.apply(P1, Action::Pass).unwrap();
        assert_eq!(world.game().state.players[0].life, 21 + i128::from(chosen));
    }
}

fn order_deaths_after_a_registered_sweep(audit: &mut Audit) {
    const SWEEP: Instruction = GrowCreatures {
        filter: CreatureFilter {
            relation: -1,
            other: true,
            subtype: None,
            keyword: Keywords::NONE,
            attacking: false,
            tokens: None,
            artifact: false,
        },
        power: -1,
        toughness: -1,
    };
    const SOURCE: CardRules = CardRules {
        effect: Effect::Creature(4, 4),
        triggers: &[
            TriggeredAbility {
                condition: TriggerCondition::SelfEnters,
                targets: TargetPlan::NONE,
                program: &[
                    SWEEP,
                    ScheduleTurnTrigger {
                        event: TurnCallbackEvent::AnyCreatureDeath,
                        ability: 1,
                        once: false,
                    },
                ],
            },
            TriggeredAbility {
                condition: TriggerCondition::Reflexive,
                targets: TargetPlan::NONE,
                program: &[SWEEP],
            },
        ],
        ..CardRules::EMPTY
    };
    const SMALL: CardRules = opener(1, 1);
    const LARGE: CardRules = opener(5, 5);
    let mut t = Deal::new(&["Grizzly Bears", "Goblin Piker", "Hill Giant"])
        .other(&["Bear Cub"])
        .rules("Grizzly Bears", &SOURCE)
        .rules("Goblin Piker", &SMALL)
        .rules("Bear Cub", &SMALL)
        .rules("Hill Giant", &LARGE)
        .start(audit);
    t.resolve("Grizzly Bears");
    t.pass();
    assert_eq!(t.kind(), K::OrderTriggers);
    assert_eq!(
        t.game().object_view(t.id("Goblin Piker")).zone,
        Zone::Graveyard
    );
    assert_eq!(t.game().object_view(t.id("Bear Cub")).zone, Zone::Graveyard);
    let [source]: [TurnCallbackView; 1] = t
        .game()
        .observe(P0)
        .turn_callbacks
        .unwrap()
        .try_into()
        .unwrap();
    assert_eq!(source.event, TurnCallbackEvent::AnyCreatureDeath);
    t.first(K::OrderTriggers);
    t.pass();
    t.pass();
    assert_eq!(t.game().object_view(t.id("Grizzly Bears")).toughness, 4);
    assert_eq!(t.game().object_view(t.id("Hill Giant")).toughness, 2);
}

fn private_library_return_association(audit: &mut Audit) {
    const WATCH: CardRules = CardRules {
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::DelayedTargetEvent,
            targets: TargetPlan::NONE,
            program: &[ReturnEventCardToHand],
        }],
        ..spell(&[ExileTopFaceDownCreateToken {
            token: Card::from_catalogue_id(5618),
            departure: 0,
        }])
    };
    let mut t = Deal::new(&["Divination", "Murder"])
        .top(&["Hill Giant"])
        .rules("Divination", &WATCH)
        .start(audit);
    t.resolve("Divination");
    let object = t.game().object_ref(t.id("Hill Giant"));
    let own = t.game().observe(P0).delayed_target_events.unwrap();
    let opposing = t.game().observe(P1).delayed_target_events.unwrap();
    assert_eq!(own[0].packet.return_link.as_ref().unwrap().object, object);
    assert!(opposing[0].packet.return_link.is_none());

    t.cast("Murder", Some(Target::Card(own[0].subject.card)));
    t.pass();
    let own = t.game().observe(P0);
    let opposing = t.game().observe(P1);
    assert_eq!(own.stack[0].return_link.as_ref().unwrap().object, object);
    assert!(opposing.stack[0].return_link.is_none());
    t.pass();
    assert_eq!(t.game().object_view(object.card).zone, Zone::Hand);
}

fn targeted_player_exiles_from_their_own_graveyard(audit: &mut Audit) {
    const MILL: CardRules = spell(&[Mill(PlayerSet::Each, MillAmount::Fixed(2))]);
    const EXILE_ONE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::Player {
                opponent_only: false,
            })),
            &[ChooseObjects {
                kind: EffectChoiceKind::ExileGraveyard,
                players: PlayerSet::Targeted,
                filter: SacrificeFilter {
                    keywords: Keywords::NONE,
                    source_only: false,
                    kinds: 0,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
                amount: 1,
                optional_skip: None,
            }],
        ),
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Opt", "Shock"])
        .rules("Opt", &MILL)
        .rules("Shock", &EXILE_ONE)
        .start(audit);
    t.resolve("Opt");
    t.cast("Shock", Some(Target::Player(P1)));
    t.pass();
    assert_eq!(t.game().actor(), Some(P1));
    assert_eq!(t.kind(), K::EffectChoice);
    let candidates: Vec<_> = t
        .game()
        .legal_actions()
        .into_iter()
        .filter_map(|action| match action {
            Action::Sacrifice { object } => Some(object),
            _ => None,
        })
        .collect();
    assert_eq!(candidates.len(), 2);
    for candidate in &candidates {
        let view = t.game().object_view(candidate.card);
        assert_eq!(
            (view.reference, view.owner, view.zone),
            (*candidate, P1, Zone::Graveyard)
        );
    }
    t.act(Action::Sacrifice {
        object: candidates[0],
    });
    assert_eq!(t.game().object_view(candidates[0].card).zone, Zone::Exile);
    assert_eq!(
        t.game().object_view(candidates[1].card).zone,
        Zone::Graveyard
    );
}

fn before_opening_payment(creature: Card) -> (SearchGame, [Vec<Card>; 2], Vec<Action>) {
    let mut decks = [vec![Card::Forest; 7], vec![Card::Island; 7]];
    decks[0][0] = creature;
    let mut host = SearchGame::new(Config {
        decks: decks.clone(),
        seed: 41,
        starting_player: P0,
        deck_rules: DeckRules::Freeform,
    })
    .unwrap();
    let mut opponent = Vec::new();
    for _ in 0..12 {
        let g = host.game();
        if g.state.step == Step::Main1 && g.state.pending == Pending::Priority {
            break;
        }
        let action = match g.state.pending {
            Pending::OpeningHand { .. } => Action::FinishOpeningHand,
            Pending::Mulligan(_) => Action::Keep,
            _ => Action::Pass,
        };
        let actor = g.actor().unwrap();
        if actor == P1 {
            opponent.push(action.clone());
        }
        host.apply(actor, action).unwrap();
    }
    for action in [
        Action::PlayLand { card: 1 },
        Action::TapMana { card: 1 },
        Action::AnnounceCast { card: 0 },
    ] {
        host.apply(P0, action).unwrap();
    }
    (host, decks, opponent)
}

#[test]
fn random_discard_cost_reconstructs_past_payment_and_reseeds_only_future_payment() {
    const CREATURE: CardRules = CardRules {
        effect: Effect::Creature(1, 1),
        extras: &CardExtras {
            additional_cost: Some(AdditionalCost::DISCARD_RANDOM_CARD),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let creature = named("Llanowar Elves");
    let _rules = fixture_rules::activate(&[(creature, &CREATURE)]);
    let (mut host, decks, opponent) = before_opening_payment(creature);
    let payment = Action::PayCosts {
        payment: [0, 0, 0, 0, 1, 0],
    };
    let discarded = |g: &Game| {
        let mut ids = (2..7).filter(|&id| g.object_view(id).zone == Zone::Graveyard);
        let id = ids.next().unwrap();
        assert!(ids.next().is_none());
        id
    };
    let before = host.search_position(P0, host.game().revision()).unwrap();
    let mut outcomes = BTreeSet::new();
    for seed in 0..8 {
        let mut world = SearchGame::from_hypothesis(
            &before,
            Hypothesis::new(decks.clone(), 41, opponent.clone()),
            seed,
        )
        .unwrap();
        let saved = world.snapshot();
        world.apply(P0, payment.clone()).unwrap();
        outcomes.insert(discarded(world.game()));
        let end = world.snapshot();
        world.restore(&saved).unwrap();
        let index = world
            .game()
            .legal_actions()
            .iter()
            .position(|a| *a == payment)
            .unwrap();
        world
            .apply_index(P0, world.game().revision(), index)
            .unwrap();
        assert_eq!(world.snapshot(), end);
    }
    assert!(outcomes.len() > 1);
    host.apply(P0, payment).unwrap();
    let after = host.search_position(P0, host.game().revision()).unwrap();
    for seed in 0..3 {
        let world = SearchGame::from_hypothesis(
            &after,
            Hypothesis::new(decks.clone(), 41, opponent.clone()),
            seed,
        )
        .unwrap();
        assert_eq!(discarded(world.game()), discarded(host.game()));
    }
}
