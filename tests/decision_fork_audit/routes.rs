use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    dom_black_red::exercise_cast(audit);
    // Extrapolate leaves two publicly known cards outside. Playing a
    // face-down creature can only obscure the one with disguise.
    let mut opponent = None;
    for (slot, name) in [(0, "Basilica Stalker"), (1, "Bubble Smuggler")] {
        let reveal = "Extrapolate the Impossible";
        let mut t = Deal::new(&["The Holodeck", reveal, reveal])
            .pool(&[
                "Basilica Stalker",
                "Forest",
                "Bubble Smuggler",
                "Island",
                "Plains",
            ])
            .start(audit);
        for index in [0, 2] {
            t.resolve(reveal);
            t.act(Action::ChooseOutsideCard { index });
            t.act(Action::ChooseOutsideCard { index: index + 1 });
            t.act(Action::ChooseOutsideRevealed { index: 1 });
        }
        t.resolve("The Holodeck");
        t.act(Action::SelectOutsideSourcePlay {
            source: t.game().object_ref(t.id("The Holodeck")),
            selection: outside_choices::Selection::Pool(slot),
        });
        assert_eq!(
            t.game().observe(P1).known_outside.unwrap()[0],
            [named("Basilica Stalker"), Card::Island]
        );
        let public = |t: &Trial<'_>| serde_json::to_value(t.game().observe(P1)).unwrap();
        let selected = public(&t);
        t.pick(|a| matches!(a, Action::AnnounceDisguise { .. }));
        let announced = public(&t);
        t.finish_payment();
        let paid = public(&t);
        assert!(
            t.game().observe(P1).face_down_spells[0]
                .underlying
                .is_none()
        );
        t.pass();
        assert_eq!(
            t.game().observe(P0).face_down_permanents[0].underlying,
            Some(named(name))
        );
        let view = t.game().observe(P1);
        assert_eq!(view.known_outside.unwrap()[0], [Card::Island]);
        assert!(view.face_down_permanents[0].underlying.is_none());
        let observed = [selected, announced, paid, public(&t)];
        if let Some(first) = &opponent {
            assert_eq!(first, &observed);
        }
        opponent = Some(observed);
    }

    {
        let mut t = Deal::new(&["Fblthp, Lost on the Range"])
            .top(&["Omnath, Locus of All"])
            .start(audit);
        t.resolve("Fblthp, Lost on the Range");
        t.pick(|a| {
            matches!(
                a,
                Action::AnnounceLibraryTopPlot {
                    phyrexian_life: Some(_),
                    ..
                }
            )
        });
        t.pick(|a| matches!(a, Action::PayPlot { .. }));
        assert_eq!(t.game().state.players[P0.index()].life, 18);
    }

    plot(audit);
    {
        const PRINTED: CardRules = CardRules {
            effect: Effect::Creature(3, 3),
            extras: &CardExtras {
                suspend: Some(SuspendCost {
                    time: 2,
                    cost: ManaCost {
                        colored: [0, 0, 0, 1, 0, 0],
                        generic: 0,
                    },
                }),
                ..CardExtras::EMPTY
            },
            ..CardRules::EMPTY
        };
        let mut t = Deal::new(&["Hill Giant"])
            .rules("Hill Giant", &PRINTED)
            .start(audit);
        let card = t.id("Hill Giant");
        t.act(Action::AnnounceSuspend {
            object: t.game().object_ref(card),
        });
        assert_eq!(t.game().observe(P0).decision, "suspend_payment");
        t.pick(|a| matches!(a, Action::PaySuspend { .. }));
        assert_eq!(t.game().counter_count(card, CounterKind::Time), 2);
    }
    {
        let mut t = Deal::new(&["Behold the Multiverse"]).start(audit);
        t.pick(|a| matches!(a, Action::AnnounceForetell { .. }));
        assert_eq!(t.game().observe(P0).decision, "foretell_payment");
        t.pick(|a| matches!(a, Action::PayForetell { .. }));
    }
    {
        let mut t = Deal::new(&["The Holodeck"])
            .pool(&["Girder Goons"])
            .start(audit);
        t.resolve("The Holodeck");
        t.pick(|a| matches!(a, Action::SelectOutsideSourcePlay { .. }));
        t.pick(|a| matches!(a, Action::AnnounceBlitzWithOrigin { .. }));
        t.finish_payment();
        t.pass();
    }

    rooms(audit);
    library(audit);
    spectacle(audit);
    evoke(audit);
    crew(audit);
    {
        let name = "Basilica Stalker";
        let mut t = Deal::new(&[name]).start(audit);
        t.act(Action::AnnounceDisguise { card: t.id(name) });
        t.pay();
        t.pass();
        t.pick(|a| matches!(a, Action::BeginFaceUp { .. }));
        t.pick(|a| matches!(a, Action::PayFaceUp { .. }));
    }
    {
        let name = "Polukranos Reborn";
        let mut t = Deal::new(&[name]).start(audit);
        t.resolve(name);
        t.announce_ability(name, 0);
        t.first(K::ActivationCost);
        t.pay();
    }
    {
        let mut t = Deal::new(&["Bushwhack"]).start(audit);
        t.announce("Bushwhack");
        t.first(K::Modes);
    }
}

fn plot(audit: &mut Audit) {
    const PLOT: CardRules = CardRules {
        static_groups: &[
            StaticAbilityGroup {
                line: 0,
                first_layer: AbilityLayer::Rule,
                fragments: &[StaticAbilityFragment::LookAtLibraryTop],
            },
            StaticAbilityGroup {
                line: 1,
                first_layer: AbilityLayer::Ability,
                fragments: &[StaticAbilityFragment::PlotFromLibraryTop],
            },
        ],
        ..opener(2, 2)
    };
    let mut t = Deal::new(&["Bear Cub"])
        .top(&["Mind Spring"])
        .rules("Bear Cub", &PLOT)
        .start(audit);
    t.pick(|a| matches!(a, Action::AnnounceLibraryTopPlot { .. }));
    t.act(Action::ChooseX { value: 3 });
    t.pick(|a| matches!(a, Action::PayPlot { .. }));
}

fn rooms(audit: &mut Audit) {
    const UNLOCK: CardRules = spell(&[Instruction::ChooseRoomDoor {
        selection: RoomSelection::Controlled,
        operation: RoomOperation::Unlock,
    }]);
    let name = "Unholy Annex // Ritual Chamber";
    let mut t = Deal::new(&[name, "Opt"]).rules("Opt", &UNLOCK).start(audit);
    t.act(Action::AnnounceRoom {
        card: t.id(name),
        door: RoomDoor::Left,
        flash_surcharge: false,
    });
    t.pay();
    t.pass();
    t.pick(|a| matches!(a, Action::BeginRoomUnlock { .. }));
    t.act(Action::AbortRoomUnlock);
    t.resolve("Opt");
    t.first(K::RoomChoice);
}

fn library(audit: &mut Audit) {
    let source = "Mikey & Don, Party Planners";
    let mut t = Deal::new(&[source, "Vizier of the Menagerie"])
        .top(&["Leonardo, Leader in Blue"])
        .start(audit);
    t.announce(source);
    t.first(K::SpellCost);
    t.pay();
    t.pass();
    t.resolve("Vizier of the Menagerie");
    t.act(Action::AnnounceCast {
        card: t.game().state.players[0].library.last().copied().unwrap(),
    });
    t.act(Action::ChooseLibraryCastPermission { with_counter: true });
}
fn evoke(audit: &mut Audit) {
    // The two Drovers make the ordinary and evoke payments identical.
    // Reconstruct each choice from play and continue past the entry.
    for generic in [0, 4] {
        let mut t = Deal::new(&["Krosan Drover", "Krosan Drover", "Emptiness"]).start(audit);
        t.resolve("Krosan Drover");
        t.resolve("Krosan Drover");
        let card = t.id("Emptiness");
        t.announce("Emptiness");
        let payment = [1, 0, 1, 0, 0, 0];
        let choice = t
            .game()
            .observe(P0)
            .cost_choices
            .into_iter()
            .find(|row| {
                row.cost
                    == ManaCost {
                        colored: payment,
                        generic,
                    }
            })
            .unwrap();
        assert!(t.game().observe(P1).cost_choices.is_empty());
        t.act(Action::ChooseSpellCost { cost: choice.index });
        t.act(Action::PayCosts { payment });
        assert_eq!(
            t.game().state.stack.last().unwrap().cast.unwrap().evoked,
            generic == 0
        );
        t.pass();
        if generic == 0 {
            t.pass();
        }
        assert_eq!(t.game().on_battlefield(card), generic == 4);
    }
}

fn spectacle(audit: &mut Audit) {
    const SOURCE: &str = "Appendage Amalgam";
    const LOSS: CardRules = spell(&[Instruction::LoseLife(
        PlayerSet::Opponent,
        AmountValue::Fixed(1),
    )]);
    const CREATURE: CardRules = CardRules {
        effect: Effect::Creature(3, 2),
        extras: &CardExtras {
            spectacle_cost: Some(ManaCost {
                colored: [0, 0, 1, 0, 0, 0],
                generic: 2,
            }),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&[SOURCE, "Opt"])
        .rules("Opt", &LOSS)
        .rules(SOURCE, &CREATURE)
        .start(audit);
    t.resolve("Opt");
    t.announce(SOURCE);
    assert_eq!(t.kind(), K::SpellCost);
    let routes = t.game().observe(P0).cost_choices;
    assert_eq!(routes.len(), 2);
    assert_eq!(routes[0].cost, routes[1].cost);
    let paid = routes.iter().find(|route| route.spectacle).unwrap();
    t.act(Action::ChooseSpellCost { cost: paid.index });
    t.pay();
    assert!(t.game().state.stack.last().unwrap().cast.unwrap().spectacle);
    t.pass();
}

fn crew(audit: &mut Audit) {
    const BODY: CardRules = opener(4, 4);
    for (name, i) in [("Trained Arynx", 0), ("War Balloon", 1)] {
        let mut t = Deal::new(&[name, "Hill Giant"])
            .rules("Hill Giant", &BODY)
            .start(audit);
        t.resolve(name);
        t.announce_ability(name, i);
        t.pick(|a| {
            matches!(
                a,
                Action::ChooseSaddler { .. } | Action::ChooseCrewer { .. }
            )
        });
        t.pick(|a| matches!(a, Action::FinishSaddle | Action::FinishCrew));
    }
}
