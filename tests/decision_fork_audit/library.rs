use super::*;
use Instruction::*;

#[test]
fn milled_and_whole_graveyard_recovery_keep_distinct_candidate_sets() {
    let mut audit = Audit::default();
    const MILL: CardRules = spell(&[Instruction::mill(PlayerSet::Controller, 1)]);
    for name in [
        "Rapid Rescue",
        "Seed of Hope",
        "Eccentric Farmer",
        "Pothole Mole",
    ] {
        let mut trial = Deal::new(&["Opt", name])
            .rules("Opt", &MILL)
            .top(&["Plains", "Mountain", "Shock", "Grizzly Bears"])
            .start(&mut audit);
        trial.resolve("Opt");
        let old = trial.game().object_ref(trial.id("Plains"));
        trial.resolve(name);
        if matches!(name, "Rapid Rescue" | "Seed of Hope") {
            assert_eq!(trial.kind(), K::RecoverMilled, "{name}");
            let fresh = trial.game().object_ref(trial.id("Mountain"));
            for viewer in [P0, P1] {
                let view = trial.game().observe(viewer).recovery_choice.unwrap();
                assert_eq!(view.candidates, [fresh]);
                assert_eq!(view.milled.len(), 2);
                assert!(!view.milled.contains(&old));
            }
            trial.reject(Action::RecoverMilled { object: Some(old) });
            trial.act(Action::RecoverMilled {
                object: Some(fresh),
            });
            assert_eq!(trial.game().object_view(fresh.card).zone, Zone::Hand);
            assert_eq!(trial.game().object_view(old.card).zone, Zone::Graveyard);
        } else {
            trial.pass();
            assert_eq!(trial.kind(), K::EffectChoice, "{name}");
            trial.act(Action::SelectGraveyardReturn { object: old });
            assert_eq!(trial.game().object_view(old.card).zone, Zone::Hand);
        }
    }
}

pub(super) fn exercise(audit: &mut Audit) {
    opponent_selects_revealed_hand_card(audit);
    {
        const LOOK: CardRules = CardRules {
            effect: Effect::Spell(
                TargetPlan::Single(TargetSpec::one(TargetRule::PLAYER)),
                &[LookAtTargetLibraryTop(3)],
            ),
            ..CardRules::EMPTY
        };
        let mut t = Deal::new(&["Opt"])
            .rules("Opt", &LOOK)
            .top(&["Island", "Plains", "Bear Cub"])
            .start(audit);
        t.cast("Opt", Some(Target::Player(P0)));
        t.pass();
        assert_eq!(t.kind(), K::EffectLibrarySelection);
        assert_eq!(
            t.game()
                .observe(P0)
                .library_selection
                .unwrap()
                .remaining
                .len(),
            3
        );
        assert!(t.game().observe(P1).library_selection.is_none());
        t.act(Action::FinishLibrarySelection);
    }
    super::grn_guilds::exercise(audit);
    replace_draw(audit);
    replace_empty_draw(audit);
    reveal_first_draw_and_cast(audit);
    top_land_tapped_or_hand(audit);
    public_exact_color_pairs(audit);
    private_exile_before_bottom_order(audit);
    {
        const EVENTS: CardRules = on_creature(&[
            Explore(Subject::Targets),
            ManifestDread,
            Instruction::mill(PlayerSet::Controller, 2),
            Instruction::may_recover_milled(MilledFilter::Permanent),
        ]);
        let mut t = Deal::new(&["Opt", "Bear Cub"])
            .rules("Opt", &EVENTS)
            .top(&["Shock", "Hill Giant", "Plains", "Island", "Forest"])
            .start(audit);
        t.resolve("Bear Cub");
        t.cast("Opt", Some(t.target("Bear Cub")));
        t.pass();
        t.pick(|a| {
            matches!(
                a,
                Action::ChooseExplore {
                    graveyard: true,
                    ..
                }
            )
        });
        t.first(K::Manifest);
        t.pick(|a| matches!(a, Action::RecoverMilled { object: Some(_) }));
    }
    {
        const EXILE: CardRules = spell(&[
            Instruction::ExileTopChoosePlay {
                amount: AmountValue::Fixed(2),
                next_turn: false,
            },
            ExileTopMayCastPaid,
        ]);
        let mut t = Deal::new(&["Opt"])
            .rules("Opt", &EXILE)
            .top(&["Island", "Plains", "Bear Cub"])
            .start(audit);
        t.resolve("Opt");
        t.pick(|a| matches!(a, Action::SelectMilled { .. }));
        t.act(Action::FinishResolutionCasts);
    }
    {
        const MILL: CardRules = spell(&[Instruction::mill(PlayerSet::Opponent, 1)]);
        const POSITION: CardRules = CardRules {
            effect: Effect::Spell(
                TargetPlan::Single(TargetSpec::one(TargetRule::graveyard(
                    0,
                    TargetRelation::Any,
                ))),
                &[OwnerLibrary(
                    OwnerLibraryChoice::ControllerChoosesTopOrBottom,
                )],
            ),
            ..CardRules::EMPTY
        };
        let mut t = Deal::new(&["Opt", "Shock"])
            .rules("Opt", &MILL)
            .rules("Shock", &POSITION)
            .other_top(&["Hill Giant"])
            .start(audit);
        t.resolve("Opt");
        let object = t.game().object_ref(t.id("Hill Giant"));
        t.cast("Shock", Some(Target::Card(object.card)));
        t.pass();
        assert_eq!(t.kind(), K::TargetLibrary);
        assert_eq!(t.game().actor(), Some(P0));
        assert_eq!(t.game().observe(P0).target_library.unwrap().target, object);
        assert!(t.game().observe(P1).target_library.is_none());
        t.act(Action::ChooseLibraryDestination {
            object,
            destination: LibraryDestination::Bottom,
        });
        assert_eq!(
            t.game().state.players[P1.index()].library.first(),
            Some(&object.card)
        );
    }
    {
        let mut t = Deal::new(&["Bear Cub", "Desynchronize"]).start(audit);
        t.resolve("Bear Cub");
        t.cast("Desynchronize", Some(t.target("Bear Cub")));
        t.pass();
        t.first(K::TargetLibrary);
        t.first(K::EffectLibrary);
    }
    {
        let mut t = Deal::new(&["Impulse"])
            .top(&["Plains", "Bear Cub", "Shock"])
            .start(audit);
        t.resolve("Impulse");
        t.first(K::EffectLibrarySelection);
    }
    {
        const SUBTYPE_PICKS: CardRules = spell(&[SelectLibrary(LibrarySelectionEffect::to_hand(
            LibraryLook::Fixed(5),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::DistinctCreatureTypes(&["Angel", "Demon", "Dragon"]),
                filter: LibrarySelectionFilter::Any,
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomRandom,
            },
        ))]);
        let mut t = Deal::new(&["Opt"])
            .rules("Opt", &SUBTYPE_PICKS)
            .top(&[
                "Graveshifter",
                "Serra Angel",
                "Abyssal Harvester",
                "Island",
                "Forest",
            ])
            .start(audit);
        t.resolve("Opt");
        assert_eq!(t.kind(), K::EffectLibrarySelection);
        let choice = t.game().library_selection_view(P0).unwrap();
        assert!(t.game().library_selection_view(P1).is_none());
        assert_eq!(choice.candidates.len(), 3);
        let pick = |index: usize| Action::SelectLibrary {
            card: choice.remaining[index].id,
        };
        t.act(pick(0));
        t.act(pick(1));
        t.act(pick(2));
        t.act(Action::FinishLibrarySelection);
    }
    {
        const DISCARD: CardRules = CardRules {
            effect: Effect::Spell(
                TargetPlan::Single(TargetSpec::one(TargetRule::OPPONENT)),
                &[RevealHandDiscardAtLeast { minimum: 3 }],
            ),
            ..CardRules::EMPTY
        };
        let mut t = Deal::new(&["Opt"])
            .rules("Opt", &DISCARD)
            .other(&["Hill Giant", "Divination"])
            .start(audit);
        t.cast("Opt", Some(Target::Player(P1)));
        t.pass();
        t.first(K::RevealedDiscard);
    }
    {
        const DRAW: CardRules = spell(&[const { Instruction::draw(1) }]);
        for top in ["Shock", "Island"] {
            let mut t = Deal::new(&["Lorehold, the Historian", "Opt"])
                .rules("Opt", &DRAW)
                .top(&[top])
                .start(audit);
            t.resolve("Lorehold, the Historian");
            t.resolve("Opt");
            if top == "Island" {
                t.act(Action::DeclineMiracle);
            } else {
                t.act(Action::RevealMiracle);
                t.pass();
                t.act(Action::FinishResolutionCasts);
            }
        }
    }
}

fn top_land_tapped_or_hand(audit: &mut Audit) {
    const TOP_LAND: CardRules = spell(&[LookTopMayPutLandOntoBattlefieldTappedElseHand]);
    for accept in [false, true] {
        let mut t = Deal::new(&["Opt"])
            .rules("Opt", &TOP_LAND)
            .top(&["Forest"])
            .start(audit);
        t.resolve("Opt");
        assert_eq!(t.kind(), K::EffectLibrarySelection);
        let choice = t.game().library_selection_view(P0).unwrap();
        let card = choice.candidates[0].card;
        assert!(t.game().library_selection_view(P1).is_none());
        if accept {
            t.act(Action::SelectLibrary { card });
        }
        t.act(Action::FinishLibrarySelection);
        let result = t.game().object_view(card);
        if accept {
            assert_eq!(result.zone, Zone::Battlefield);
            assert!(result.tapped);
        } else {
            assert_eq!(result.zone, Zone::Hand);
        }
    }
}

fn replace_draw(audit: &mut Audit) {
    const DOUBLE: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::DoubleDraw],
        }],
        ..opener(2, 2)
    };
    const EXILE: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::ReplaceDrawWithTopExilePlay(2)],
        }],
        ..opener(2, 2)
    };
    let mut t = Deal::new(&["Divination", "Hill Giant", "Bear Cub"])
        .rules("Hill Giant", &DOUBLE)
        .rules("Bear Cub", &EXILE)
        .start(audit);
    t.resolve("Divination");
    assert_eq!(t.game().observe(P0).decision, "draw_replacement");
    t.pick(|a| matches!(a, Action::ChoosePersistentDrawExile { .. }));
    t.pick(|a| matches!(a, Action::ChooseDrawReplacement { .. }));
}

fn replace_empty_draw(audit: &mut Audit) {
    const WIN: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::WinInsteadOfEmptyLibraryDraw],
        }],
        ..opener(2, 2)
    };
    const SKIP: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::SkipEmptyLibraryDraws],
        }],
        ..opener(2, 2)
    };
    const DRAW_SIX: CardRules = spell(&[Instruction::draw(6)]);
    let mut t = Deal::new(&["Divination", "Hill Giant", "Bear Cub"])
        .rules("Hill Giant", &WIN)
        .rules("Bear Cub", &SKIP)
        .rules("Divination", &DRAW_SIX)
        .start(audit);
    t.resolve("Divination");
    assert_eq!(t.game().observe(P0).decision, "draw_replacement");
    t.pick(|a| matches!(a, Action::ChooseWinEmptyDrawReplacement { .. }));
    assert_eq!(t.game().outcome(), Some(Outcome::Winner(P0)));
}

fn reveal_first_draw_and_cast(audit: &mut Audit) {
    const PROVIDER: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::RevealFirstDraw { trigger: 0 }],
        }],
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::RevealedFirstDraw,
            targets: TargetPlan::NONE,
            program: &[CopyRevealedDrawMayCast {
                generic_reduction: 2,
            }],
        }],
        ..opener(2, 2)
    };
    const DRAW_TWO: CardRules = spell(&[Instruction::draw(2)]);
    let mut t = Deal::new(&["Quick Study", "Hill Giant"])
        .rules("Quick Study", &DRAW_TWO)
        .rules("Hill Giant", &PROVIDER)
        .top(&["Divination", "Forest"])
        .start(audit);
    t.resolve("Quick Study");
    assert_eq!(t.kind(), K::MiracleReveal);
    let offer = t.game().observe(P0).first_draw_reveal.unwrap();
    assert_eq!(offer.card, named("Divination"));
    assert!(t.game().observe(P1).first_draw_reveal.is_none());
    t.act(Action::RevealDrawnCard);
    t.pass();
    assert_eq!(t.kind(), K::ResolutionCasts);
    t.pick(|a| matches!(a, Action::CastRevealedDuringResolution { .. }));
    t.pay();
    t.pass();
}

fn public_exact_color_pairs(audit: &mut Audit) {
    const SELECT: CardRules = spell(&[SelectLibrary(LibrarySelectionEffect {
        spec: LibrarySelectionSpec {
            count: LibrarySelectionCount::DistinctTwoColorPairs,
            filter: LibrarySelectionFilter::Any,
            optional: false,
            reveal: true,
            remainder: LibraryRemainder::BottomRandom,
        },
        look: LibraryLook::Fixed(5),
        destination: LibraryPickDestination::Hand,
        public: true,
        maximum_mana_value: None,
    })]);
    let mut t = Deal::new(&["Opt"])
        .rules("Opt", &SELECT)
        .top(&[
            "Corpse Knight",
            "Corpse Knight",
            "Empyrean Eagle",
            "Shock",
            "Island",
        ])
        .start(audit);
    t.resolve("Opt");
    assert_eq!(t.kind(), K::EffectLibrarySelection);
    let choice = t.game().library_selection_view(P1).unwrap();
    assert_eq!((choice.minimum, choice.maximum), (2, 2));
    assert_eq!(choice.remaining.len(), 5);
    assert_eq!(choice.candidates.len(), 3);
    for index in [1, 2] {
        t.act(Action::SelectLibrary {
            card: choice.remaining[index].id,
        });
    }
    t.act(Action::FinishLibrarySelection);
    assert_eq!(t.kind(), K::Priority);
    assert!(t.game().observe(P1).known_library_top[P0.index()].is_none());
}

fn private_exile_before_bottom_order(audit: &mut Audit) {
    const SELECT: CardRules = spell(&[SelectLibrary(LibrarySelectionEffect {
        spec: LibrarySelectionSpec {
            count: LibrarySelectionCount::Fixed(1),
            filter: LibrarySelectionFilter::Any,
            optional: false,
            reveal: false,
            remainder: LibraryRemainder::BottomAny,
        },
        look: LibraryLook::Fixed(3),
        destination: LibraryPickDestination::ExileFaceDownCastByKind(1),
        public: false,
        maximum_mana_value: None,
    })]);
    let mut t = Deal::new(&["Opt"])
        .rules("Opt", &SELECT)
        .top(&["Bear Cub", "Forest", "Shock"])
        .start(audit);
    t.resolve("Opt");
    let selection = t.game().library_selection_view(P0).unwrap();
    let card = selection.remaining[0].id;
    assert_eq!(selection.remaining[0].card, named("Bear Cub"));
    assert!(t.game().library_selection_view(P1).is_none());
    t.act(Action::SelectLibrary { card });
    t.act(Action::FinishLibrarySelection);
    assert_eq!(t.game().object_view(card).zone, Zone::Exile);
    let object = t.game().object_ref(card);
    assert!(t.game().can_view_hideaway(P0, object));
    assert!(!t.game().can_view_hideaway(P1, object));
    t.pick(|a| matches!(a, Action::OrderLibraryBottom { .. }));
    if t.kind() == K::EffectLibrarySelection {
        t.pick(|a| matches!(a, Action::OrderLibraryBottom { .. }));
    }
    t.act(Action::AnnounceExile { card });
    t.pay();
}

fn opponent_selects_revealed_hand_card(audit: &mut Audit) {
    const REVEAL: CardRules = spell(&[Instruction::OpponentChoosesRevealedTopTwo(
        CounterKind::Silver,
    )]);
    let mut t = Deal::new(&["Opt"])
        .rules("Opt", &REVEAL)
        .top(&["Grizzly Bears", "Hill Giant"])
        .start(audit);
    t.resolve("Opt");
    assert_eq!(t.kind(), K::EffectLibrarySelection);
    assert_eq!(t.game().actor(), Some(P1));
    let left = t.game().observe(P0).library_selection.unwrap();
    let right = t.game().observe(P1).library_selection.unwrap();
    assert!(left.public && right.public);
    let chosen = right
        .remaining
        .iter()
        .find(|card| card.card == named("Grizzly Bears"))
        .unwrap()
        .id;
    let exiled = right
        .remaining
        .iter()
        .find(|card| card.card == named("Hill Giant"))
        .unwrap()
        .id;
    t.reject(Action::FinishLibrarySelection);
    t.act(Action::SelectLibrary { card: chosen });
    if t.kind() == K::EffectLibrarySelection {
        t.act(Action::FinishLibrarySelection);
    }
    assert_eq!(t.game().object_view(chosen).zone, Zone::Hand);
    assert!(
        t.game()
            .state
            .known_hand
            .contains(&t.game().object_ref(chosen))
    );
    assert_eq!(t.game().object_view(exiled).zone, Zone::Exile);
    assert_eq!(t.game().counter_count(exiled, CounterKind::Silver), 1);
}

#[test]
fn private_top_pick_reveals_selected_card_before_private_bottom_order() {
    const SELECT: CardRules = spell(&[SelectLibrary(LibrarySelectionEffect {
        spec: LibrarySelectionSpec {
            count: LibrarySelectionCount::Fixed(1),
            filter: LibrarySelectionFilter::BasicLand,
            optional: true,
            reveal: true,
            remainder: LibraryRemainder::BottomAny,
        },
        look: LibraryLook::Fixed(3),
        destination: LibraryPickDestination::Top,
        public: false,
        maximum_mana_value: None,
    })]);
    let mut audit = Audit::default();
    {
        let mut trial = Deal::new(&["Opt"])
            .rules("Opt", &SELECT)
            .top(&["Bear Cub", "Swamp", "Shock"])
            .start(&mut audit);
        trial.resolve("Opt");
        let looked = trial.game().library_selection_view(P0).unwrap();
        assert!(trial.game().library_selection_view(P1).is_none());
        let swamp = looked.remaining[1].id;
        assert_eq!(looked.remaining[1].card, Card::Swamp);
        trial.act(Action::SelectLibrary { card: swamp });
        trial.act(Action::FinishLibrarySelection);
        let reveals = trial.game().observe(P1).zone_reveals;
        assert_eq!(reveals.len(), 1);
        assert_eq!(reveals[0].card, Card::Swamp);
        assert!(trial.game().library_selection_view(P1).is_none());
        for index in [0, 2] {
            trial.act(Action::OrderLibraryBottom {
                card: looked.remaining[index].id,
            });
        }
        let top = trial.game().observe(P1).known_library_top[P0.index()].unwrap();
        assert_eq!(top.card, Card::Swamp);
    }
    audit.check(&[K::EffectLibrarySelection]);
}

#[test]
fn mandatory_first_draw_is_public_at_the_target_choice_in_reconstructed_worlds() {
    const PROVIDER: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::RevealFirstOwnTurnDraw {
                land: 0,
                nonland: 1,
            }],
        }],
        triggers: &[
            TriggeredAbility::untargeted(
                TriggerCondition::RevealedFirstDraw,
                &[Instruction::draw(1)],
            ),
            TriggeredAbility {
                condition: TriggerCondition::RevealedFirstDraw,
                targets: TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
                program: &[Instruction::damage(3)],
            },
        ],
        ..opener(2, 2)
    };
    let mut audit = Audit::default();
    let mut t = Deal::new(&["Quick Study", "Hill Giant"])
        .rules("Hill Giant", &PROVIDER)
        .top(&["Bear Cub", "Island"])
        .start(&mut audit);
    t.resolve("Quick Study");
    let known = t.game().observe(P1).known_hand;
    assert!(known.contains(&t.game().object_ref(t.id("Bear Cub"))));
    assert!(!known.contains(&t.game().object_ref(t.id("Island"))));
    t.act(Action::ChooseTarget {
        target: Target::Player(P1),
    });
    t.pass();
}

#[test]
fn simultaneous_reveals_remain_public_across_the_optional_library_move() {
    const TOPS: CardRules = spell(&[
        RevealEachLibraryTop,
        Instruction::may(2),
        PutRememberedLibraryCardsIntoGraveyards,
        Skip(1),
        Draw(PlayerSet::Each, AmountValue::Fixed(1)),
    ]);
    let mut audit = Audit::default();
    for accept in [false, true] {
        let mut trial = Deal::new(&["Opt"])
            .rules("Opt", &TOPS)
            .top(&["Island"])
            .other_top(&["Mountain"])
            .start(&mut audit);
        trial.resolve("Opt");
        for viewer in [P0, P1] {
            let tops = trial.game().observe(viewer).known_library_top;
            assert_eq!(tops[0].unwrap().card, Card::Island);
            assert_eq!(tops[1].unwrap().card, Card::Mountain);
        }
        trial.act(Action::ChooseOptional { accept });
    }
}
