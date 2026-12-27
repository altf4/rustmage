use super::*;

pub(super) fn exercise(audit: &mut Audit) {
    return_for_entry_counter(audit);
    for (land, kind) in [
        ("Mirage Mesa", K::EntryValue),
        ("Watery Grave", K::EntryLife),
        ("Fortified Beachhead", K::EntryBehold),
    ] {
        let mut t = Deal::new(&[land, "Earth Kingdom Soldier"]).start(audit);
        t.land(land);
        t.first(kind);
    }
    {
        let mut t = Deal::new(&["Spelunking", "Mirage Mesa"]).start(audit);
        t.resolve("Spelunking");
        // Play the land while Spelunking is in effect, through its ETB choice.
        t.pass();
        let mesa = t.id("Mirage Mesa");
        t.pick(|a| matches!(a, Action::PutHandLand { object } if object.card == mesa));
        t.first(K::EntryReplacement);
    }
    {
        let mut t = Deal::new(&["Spider-Punk", "Mirrorhall Mimic"]).start(audit);
        t.resolve("Spider-Punk");
        t.first(K::EntryRiot);
        t.resolve("Mirrorhall Mimic");
        t.pick(|a| matches!(a, Action::ChooseEntryCopy { object: Some(_) }));
    }
    {
        const RIOT_PROVIDER: CardRules = CardRules {
            effect: Effect::Permanent,
            static_groups: &[
                StaticAbilityGroup {
                    line: 0,
                    first_layer: AbilityLayer::Rule,
                    fragments: &[StaticAbilityFragment::ControlledSpellsUncounterable(1)],
                },
                StaticAbilityGroup {
                    line: 1,
                    first_layer: AbilityLayer::Ability,
                    fragments: &[StaticAbilityFragment::KeywordGrant(
                        0,
                        KeywordGrant {
                            condition: None,
                            requires_life_gain: false,
                            filter: CreatureFilter {
                                relation: 0,
                                other: false,
                                subtype: None,
                                keyword: Keywords::NONE,
                                attacking: false,
                                tokens: Some(false),
                                artifact: false,
                            },
                            source_only: false,
                            own_turn: false,
                            keywords: Keywords::RIOT,
                        },
                    )],
                },
            ],
            ..CardRules::EMPTY
        };
        let mut t = Deal::new(&["Glorious Anthem", "Bear Cub"])
            .rules("Glorious Anthem", &RIOT_PROVIDER)
            .start(audit);
        t.resolve("Glorious Anthem");
        let entrant = t.id("Bear Cub");
        t.resolve("Bear Cub");
        assert_eq!(t.kind(), K::EntryRiot);
        let offer = t.game().observe(P0).entry_riot.unwrap();
        assert_eq!(offer.entrant, t.game().object_ref(entrant));
        assert_eq!(offer.remaining, 1);
        t.act(Action::ChooseEntryRiot { counter: true });
        assert_eq!(t.game().object_view(entrant).zone, Zone::Battlefield);
        assert_eq!(t.game().counter_count(entrant, CounterKind::PlusOne), 1);
    }
    const MILL: CardRules = spell(&[Instruction::Mill(
        PlayerSet::Controller,
        MillAmount::Fixed(2),
    )]);
    {
        let mut t = Deal::new(&["Opt", "Mimeoplasm, Revered One"])
            .rules("Opt", &MILL)
            .top(&["Bear Cub", "Grizzly Bears"])
            .start(audit);
        t.resolve("Opt");
        t.announce("Mimeoplasm, Revered One");
        t.act(Action::ChooseX { value: 1 });
        t.finish_payment();
        t.pass();
        t.first(K::EntryExile);
    }
    {
        let mut t = Deal::new(&["Opt", "Bear Cub", "Superior Spider-Man"])
            .rules("Opt", &MILL)
            .top(&["Visage Bandit", "Waxen Shapethief"])
            .start(audit);
        t.resolve("Opt");
        t.resolve("Bear Cub");
        t.resolve("Superior Spider-Man");
        let bandit = t.game().object_ref(t.id("Visage Bandit"));
        t.act(Action::ChooseEntryCopy {
            object: Some(bandit),
        });
        t.act(Action::ChooseEntryCopy { object: None });
        t.pass();
    }
}

fn return_for_entry_counter(audit: &mut Audit) {
    const RETURN: CardRules = CardRules {
        effect: Effect::Creature(3, 2),
        extras: &CardExtras {
            entry_choice: Some(EntryChoiceKind::ReturnControlledNonlandForCounter(
                CounterKind::PlusOne,
            )),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Hill Giant", "Bear Cub"])
        .rules("Hill Giant", &RETURN)
        .start(audit);
    t.resolve("Bear Cub");
    t.resolve("Hill Giant");
    assert_eq!(t.kind(), K::EntryValue);
    let cube = t.id("Bear Cub");
    t.act(Action::ChooseEntryValue {
        value: EntryChoiceValue::Object(t.game().object_ref(cube)),
    });
    assert_eq!(t.game().object_view(cube).zone, Zone::Hand);
}
