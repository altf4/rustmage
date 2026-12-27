use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    opening_reveal(audit);
    let mut t = Deal::new(&[]).seven().begin(audit);
    t.act(Action::Mulligan);
    t.act(Action::Keep);
    t.first(K::Bottom);
    drop(t);

    let mut t = Deal::new(&[])
        .companion("Keruga, the Macrosage")
        .begin(audit);
    t.act(Action::ChooseCompanion { index: Some(0) });
    t.act(Action::ChooseCompanion { index: None });
    t.open();
    t.mana();
    t.act(Action::BeginCompanion);
    t.pick(|a| matches!(a, Action::PayCompanion { .. }));
    drop(t);

    let name = "Dire-Strain Rampage";
    let mut t = Deal::new(&[name]).start(audit);
    t.cast(name, Some(t.target(STARTER)));
    t.pass();
    t.act(Action::ChooseOptional { accept: true });
    t.act(Action::FinishSearch);
    drop(t);

    outside(audit);
    other_outside_choices(audit);
    legendary(audit);
}

fn opening_reveal(audit: &mut Audit) {
    const REVEALER: CardRules = CardRules {
        effect: Effect::Creature(4, 4),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[Instruction::Scry(3)],
        }],
        extras: &CardExtras {
            opening_hand_upkeep_trigger: Some(0),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let name = "Air Elemental";
    let mut t = Deal::new(&[name, "Leyline of Anticipation"])
        .other(&[name])
        .rules(name, &REVEALER)
        .begin(audit);
    t.act(Action::Keep);
    t.act(Action::Keep);
    t.pick(|action| matches!(action, Action::BeginOnBattlefield { .. }));
    t.pick(|action| matches!(action, Action::RevealOpeningHand { .. }));
    assert_eq!(t.game().observe(P1).known_hand.len(), 1);
    t.act(Action::FinishOpeningHand);
    t.pick(|action| matches!(action, Action::RevealOpeningHand { .. }));
    assert_eq!(t.game().observe(P0).known_hand.len(), 2);
    t.act(Action::FinishOpeningHand);
    for player in [P0, P1] {
        t.until(K::EffectLibrary);
        let view = t.game().observe(player).library_choice.unwrap();
        assert_eq!(view.remaining.len(), 3);
        assert!(t.game().observe(player.other()).library_choice.is_none());
        for _ in 0..3 {
            t.pick(|action| {
                matches!(
                    action,
                    Action::ArrangeLibrary {
                        destination: LibraryDestination::Top,
                        ..
                    }
                )
            });
        }
    }
}

fn outside(audit: &mut Audit) {
    let mut t = Deal::new(&["Wish"]).pool(&["Mountain"]).start(audit);
    t.resolve("Wish");
    let select = Action::SelectGrantedOutsidePlay {
        selection: outside_choices::Selection::Pool(0),
    };
    t.act(select.clone());
    t.act(Action::CancelOutsideSourcePlay);
    t.act(select);
    t.act(Action::PlaySelectedOutsideLand);
    drop(t);

    // The selected card must remain private while reconstructing its free
    // alternative. Casting it uses the play granted by Wish.
    let mut t = Deal::new(&["Fires of Invention", "Wish"])
        .pool(&["Aegis Turtle"])
        .start(audit);
    t.land("Forest");
    t.resolve("Fires of Invention");
    t.main_phase(3);
    t.mana();
    t.resolve("Wish");
    t.act(Action::SelectGrantedOutsidePlay {
        selection: outside_choices::Selection::Pool(0),
    });
    t.pick(|a| {
        matches!(
            a,
            Action::AnnounceFreeWithOrigin {
                origin: PaidCastOrigin::GrantedOutsidePlay,
                ..
            }
        )
    });
    t.act(Action::PayCosts { payment: [0; 6] });
    t.pass();
    assert!(t.game().on_battlefield(t.id("Aegis Turtle")));
    assert_eq!(t.game().observe(P1).players[0].outside_plays_remaining, 0);
    drop(t);

    use OutsideEntryEffectDestination::*;
    const SELF_REPLACEMENT: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::RevealTwoOutsideCardsWithSelf(&[
                SelfOutsideEntryTemplate {
                    from: Hand,
                    to: Prevent,
                },
                SelfOutsideEntryTemplate {
                    from: Hand,
                    to: Exile,
                },
            ])],
        ),
        ..CardRules::EMPTY
    };
    for name in ["Extrapolate the Impossible", "Opt"] {
        let mut t = Deal::new(&[name])
            .rules("Opt", &SELF_REPLACEMENT)
            .pool(&["Island", "Forest"])
            .start(audit);
        t.resolve(name);
        t.act(Action::ChooseOutsideCard { index: 0 });
        t.act(Action::ChooseOutsideCard { index: 1 });
        t.act(Action::ChooseOutsideRevealed { index: 0 });
        if name == "Opt" {
            t.act(Action::ChooseOutsideSelfReplacement { effect: 1 });
        }
    }
}

fn legendary(audit: &mut Audit) {
    let name = "Turtles Forever";
    let mut t = Deal::new(&[name])
        .top(&["Krenko, Mob Boss"])
        .pool(&["Muldrotha, the Gravetide", "Kellan, Planar Trailblazer"])
        .start(audit);
    t.resolve(name);
    t.act(Action::ChooseLegendarySearchZones {
        library: true,
        outside: true,
    });
    t.pick(|a| matches!(a, Action::ChooseSearch { .. }));
    for index in [0, 1] {
        t.act(Action::ChooseOutsideCard { index })
    }
    t.act(Action::FinishSearch);
    for index in [0, 1] {
        t.act(Action::ChooseLegendaryFound { index })
    }
    t.act(Action::FinishSearch);
}

fn other_outside_choices(audit: &mut Audit) {
    for (name, request) in [
        ("North Wind Avatar", "Bear Cub"),
        ("Legion Angel", "Legion Angel"),
    ] {
        let mut t = Deal::new(&[name]).pool(&[request]).start(audit);
        t.resolve(name);
        t.pass();
        t.act(Action::ChooseOutsideCard { index: 0 });
        t.act(Action::Pass);
    }
    {
        const WISH: CardRules = spell(&[Instruction::ChooseOutsideNoncreatureCard]);
        let mut t = Deal::new(&["Opt"])
            .pool(&["Bear Cub", "Island"])
            .rules("Opt", &WISH)
            .start(audit);
        t.resolve("Opt");
        t.act(Action::ChooseOutsideCard { index: 1 });
        t.act(Action::Pass);
    }
    {
        const WISH: CardRules = spell(&[Instruction::ChooseOutsideCreatureCard]);
        let mut t = Deal::new(&["Opt"])
            .pool(&["Bear Cub", "Island"])
            .rules("Opt", &WISH)
            .start(audit);
        t.resolve("Opt");
        assert!(
            !t.game()
                .legal_actions()
                .contains(&Action::ChooseOutsideCard { index: 1 })
        );
        assert!(t.game().observe(P1).outside_choice.unwrap().pool.is_none());
        t.act(Action::ChooseOutsideCard { index: 0 });
        assert!(t.game().observe(P1).objects.iter().any(|object| {
            object.owner == P0
                && object.zone == Zone::Hand
                && object.card == Card::from_name("Bear Cub").unwrap()
        }));
        t.act(Action::Pass);
    }
    {
        const TOP: CardRules = spell(&[Instruction::ChooseOutsideCardToLibraryTop]);
        let mut t = Deal::new(&["Opt"])
            .pool(&["Island"])
            .rules("Opt", &TOP)
            .start(audit);
        t.resolve("Opt");
        t.act(Action::ChooseOutsideCard { index: 0 });
        t.act(Action::Pass);
    }
    {
        const OUTSIDE: CardRules = spell(&[Instruction::SearchLibraryGraveyardOrOutsideToHand(
            SearchFilter::Creature,
        )]);
        let mut t = Deal::new(&["Opt"])
            .rules("Opt", &OUTSIDE)
            .pool(&["Bear Cub"])
            .start(audit);
        t.resolve("Opt");
        t.act(Action::OpenCombinedSearchSource {
            source: CombinedSearchSource::Outside,
        });
        t.act(Action::ChooseCombinedOutsideCard { index: 0 });
        t.act(Action::FinishSearch);
    }
    for discard in [false, true] {
        let mut t = Deal::new(&["Hunt for Specimens"])
            .pool(&["Airbending Lesson"])
            .start(audit);
        t.resolve("Hunt for Specimens");
        assert_eq!(t.game().observe(P0).decision, "learn");
        if discard {
            t.pick(|a| matches!(a, Action::Discard { .. }));
        } else {
            t.act(Action::ChooseOutsideCard { index: 0 });
        }
        t.act(Action::Pass);
    }
}
