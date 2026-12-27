use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    opposing_linked_activation(audit);
    greatest_mana_value_return(audit);
    opposite_side_activation(audit);
    graveyard_forms(audit);
    const LOOK: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::ReplaceDrawWithTopThreeChooseHandRestGraveyard],
        }],
        ..opener(2, 2)
    };
    const DOUBLE: CardRules = CardRules {
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::DoubleDraw],
        }],
        ..opener(2, 2)
    };
    const DRAW: CardRules = spell(&[Instruction::Draw(PlayerSet::Controller, 1)]);
    let mut t = Deal::new(&["Hill Giant", "Bear Cub", "Opt"])
        .rules("Hill Giant", &LOOK)
        .rules("Bear Cub", &DOUBLE)
        .rules("Opt", &DRAW)
        .top(&["Plains", "Shock", "Forest", "Island", "Mountain"])
        .start(audit);
    t.resolve("Opt");
    assert_eq!(t.kind(), K::MiracleReveal);
    assert_eq!(t.game().observe(P1).decision, "draw_replacement");
    assert!(t.game().observe(P1).library_selection.is_none());
    t.pick(|action| matches!(action, Action::ChooseDrawReplacement { .. }));
    for names in [
        &["Plains", "Shock", "Forest"][..],
        &["Island", "Mountain"][..],
    ] {
        assert_eq!(t.kind(), K::MiracleReveal);
        assert_eq!(t.game().observe(P1).decision, "library_selection");
        assert!(t.game().observe(P1).library_selection.is_none());
        let frame = t.game().observe(P0).library_selection.unwrap();
        assert_eq!(
            frame
                .remaining
                .iter()
                .map(|view| view.card)
                .collect::<Vec<_>>(),
            names.iter().map(|name| named(name)).collect::<Vec<_>>()
        );
        t.act(Action::SelectLibrary {
            card: frame.candidates[0].card,
        });
    }
    assert_eq!(t.kind(), K::Priority);
    assert_eq!(t.game().state.players[P0.index()].cards_drawn_this_turn, 0);
}

fn graveyard_forms(audit: &mut Audit) {
    use Instruction::*;
    const TOP_LAND: CardRules = spell(&[
        Mill(PlayerSet::Controller, MillAmount::Fixed(3)),
        ChooseObjects {
            kind: EffectChoiceKind::PutOwnedGraveyardCardOnTop { kinds: 2 },
            players: PlayerSet::Controller,
            filter: SacrificeFilter {
                kinds: 0,
                keywords: Keywords::NONE,
                other: false,
                source_only: false,
                nonland: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
            amount: 1,
            optional_skip: Some(0),
        },
    ]);
    const MUST_EXILE: CardRules = spell(&[
        Mill(PlayerSet::Controller, MillAmount::Fixed(2)),
        ExileGraveyardCardsOfKindsThenSkip {
            kinds: 1,
            amount: 1,
            skip: 1,
        },
        LoseLife(PlayerSet::Controller, 2),
    ]);

    let mut t = Deal::new(&["Opt"])
        .rules("Opt", &TOP_LAND)
        .top(&["Plains", "Shock", "Island"])
        .start(audit);
    t.resolve("Opt");
    assert_eq!(t.kind(), K::EffectChoice);
    let choice = t.game().observe(P0).effect_choice.unwrap();
    assert_eq!(choice.candidates.len(), 2);
    assert!(choice.optional);
    let put_top = choice.candidates[0];
    t.act(Action::ChooseEffectObject { object: put_top });
    assert_eq!(t.game().top_library_card(P0), Some(put_top.card));
    drop(t);

    let mut t = Deal::new(&["Opt"])
        .rules("Opt", &MUST_EXILE)
        .top(&["Plains", "Bear Cub"])
        .start(audit);
    t.resolve("Opt");
    assert_eq!(t.kind(), K::EffectChoice);
    let choice = t.game().observe(P0).effect_choice.unwrap();
    assert_eq!(choice.candidates.len(), 1);
    assert!(!choice.optional);
    let payment = choice.candidates[0];
    t.act(Action::Sacrifice { object: payment });
    assert_eq!(t.game().object_view(payment.card).zone, Zone::Exile);
}

fn opposite_side_activation(audit: &mut Audit) {
    const FEATURES: CardRules = CardRules {
        activated: &[ActivatedAbility {
            origin: ActivationOrigin::BattlefieldAnyPlayer,
            cost: ActivationCost {
                generic: 2,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            ..ability(&[Instruction::RemoveAbilities {
                subject: Subject::Source,
                duration: AnimationDuration::EndOfTurn,
            }])
        }],
        keywords: Keywords::HEXPROOF,
        ..opener(6, 6)
    };
    const DRAW: CardRules = spell(&[Instruction::Draw(PlayerSet::Controller, 1)]);
    let mut t = Deal::new(&["Opt"])
        .other(&["Hill Giant"])
        .rules("Hill Giant", &FEATURES)
        .rules("Opt", &DRAW)
        .start(audit);
    let source = t.id("Hill Giant");
    assert_eq!(t.game().object_view(source).controller, P1);
    t.cast("Opt", None);
    assert_eq!(t.game().state.stack.len(), 1);
    t.announce_ability("Hill Giant", 0);
    t.pay();
    assert_eq!(t.game().state.stack.last().unwrap().controller, P0);
    t.pass();
    assert!(
        !t.game()
            .object_view(source)
            .keywords
            .contains(Keywords::HEXPROOF)
    );
    t.pass();
}

fn greatest_mana_value_return(audit: &mut Audit) {
    const CREATURE: CardRules = opener(2, 2);
    const DISCARD_AFTER_RETURN: CardRules = spell(&[
        Instruction::ChooseObjects {
            kind: EffectChoiceKind::ReturnGreatestManaValueNonlandToHand,
            players: PlayerSet::Opponent,
            filter: SacrificeFilter {
                kinds: 0,
                keywords: Keywords::NONE,
                other: false,
                source_only: false,
                nonland: false,
                tokens: None,
                artifact_enchantment_or_token: false,
                subtype: None,
            },
            amount: 1,
            optional_skip: None,
        },
        Instruction::Discard(PlayerSet::Opponent, 1),
    ]);
    let mut t = Deal::new(&["Opt"])
        .other(&["Grizzly Bears", "Bear Cub", "Shock"])
        .rules("Opt", &DISCARD_AFTER_RETURN)
        .rules("Grizzly Bears", &CREATURE)
        .rules("Bear Cub", &CREATURE)
        .start(audit);
    t.resolve("Opt");
    assert_eq!(t.kind(), K::EffectChoice);
    assert_eq!(t.game().actor(), Some(P1));
    let bear = t.id("Bear Cub");
    let object = t.game().object_ref(bear);
    assert_eq!(
        t.game().observe(P0).effect_choice.unwrap().candidates.len(),
        2
    );
    t.act(Action::ChooseEffectObject { object });
    assert_eq!(t.game().object_view(bear).zone, Zone::Hand);
    assert_eq!(t.kind(), K::EffectDiscard);
    t.act(Action::Discard { card: bear });
    assert_eq!(t.game().object_view(bear).zone, Zone::Graveyard);
}

fn opposing_linked_activation(audit: &mut Audit) {
    const DONOR: CardRules = CardRules {
        activated: &[ActivatedAbility {
            origin: ActivationOrigin::BattlefieldAnyPlayer,
            cost: ActivationCost {
                generic: 2,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            ..ability(&[Instruction::RemoveAbilities {
                subject: Subject::Source,
                duration: AnimationDuration::EndOfTurn,
            }])
        }],
        ..opener(6, 6)
    };
    const BORROWER: CardRules = CardRules {
        keywords: Keywords::HEXPROOF,
        ..opener(2, 2)
    };
    const OPPOSING_MANA: CardRules = CardRules {
        effect: Effect::Permanent,
        activated: &[ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            ..ability(&[Instruction::AddMana(ManaProduction::Fixed([
                0, 0, 0, 0, 2, 0,
            ]))])
        }],
        ..opener(0, 1)
    };
    const MILL: CardRules = spell(&[Instruction::Mill(
        PlayerSet::Controller,
        MillAmount::Fixed(1),
    )]);
    let mut t = Deal::new(&["Agatha's Soul Cauldron", "Grizzly Bears", "Opt"])
        .other(&["Springleaf Drum"])
        .top(&["Hill Giant"])
        .rules("Hill Giant", &DONOR)
        .rules("Grizzly Bears", &BORROWER)
        .rules("Springleaf Drum", &OPPOSING_MANA)
        .rules("Opt", &MILL)
        .start(audit);
    t.resolve("Opt");
    t.resolve("Agatha's Soul Cauldron");
    t.announce_ability("Agatha's Soul Cauldron", 0);
    t.target_card("Hill Giant");
    t.finish_payment();
    t.pass();
    t.target_card("Grizzly Bears");
    t.pass();
    let borrower = t.id("Grizzly Bears");
    assert_eq!(t.game().counter_count(borrower, CounterKind::PlusOne), 1);

    t.act(Action::Pass);
    assert_eq!(t.game().actor(), Some(P1));
    t.pick(|action| matches!(action, Action::AnnounceBorrowedAbility { card, .. } if *card == borrower));
    let mana_source = t.id("Springleaf Drum");
    t.pick(|action| matches!(action, Action::ActivateMana { card, .. } if *card == mana_source));
    t.pay();
    assert_eq!(t.game().state.stack.last().unwrap().controller, P1);
    t.pass();
    assert!(
        !t.game()
            .object_view(borrower)
            .keywords
            .contains(Keywords::HEXPROOF)
    );
}
