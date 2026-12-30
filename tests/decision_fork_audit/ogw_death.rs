use super::*;

fn return_after_tokens(audit: &mut Audit, provider: &'static CardRules) {
    const VICTIM: CardRules = opener(3, 3);
    let mut t = Deal::new(&[
        "Grizzly Bears",
        "Metallic Mimic",
        "Touch the Spirit Realm",
        "Doubling Season",
        "Doubling Season",
        "Planar Cleansing",
    ])
    .other(&["Hill Giant"])
    .rules("Grizzly Bears", provider)
    .rules("Hill Giant", &VICTIM)
    .start(audit);
    let mimic = t.id("Metallic Mimic");
    let choose = |name| Action::ChooseEntryValue {
        value: EntryChoiceValue::CreatureType(CreatureType::printed(name)),
    };
    t.resolve("Metallic Mimic");
    t.act(choose("Bear"));
    t.resolve("Touch the Spirit Realm");
    t.act(Action::ChooseTarget {
        target: Target::Card(mimic),
    });
    if t.game().legal_actions().contains(&Action::FinishTargets) {
        t.act(Action::FinishTargets);
    }
    t.pass();
    assert_eq!(t.game().object_view(mimic).zone, Zone::Exile);
    t.resolve("Doubling Season");
    t.resolve("Doubling Season");
    t.resolve("Planar Cleansing");
    t.first(K::Replacement);
    assert_eq!(t.kind(), K::EntryValue);
    assert_eq!(t.game().controlled_token_ids(P0).count(), 4);
    assert_eq!(t.game().object_view(mimic).zone, Zone::Exile);
    t.act(choose("Zombie"));
    assert!(t.game().on_battlefield(mimic));
    assert!(t.game().has_subtype(mimic, "Zombie"));
    for id in t.game().controlled_token_ids(P0) {
        assert_eq!(t.game().counter_count(id, CounterKind::PlusOne), 0);
    }
}

pub(super) fn exercise(audit: &mut Audit) {
    const PROVIDER: CardRules = CardRules {
        extras: &CardExtras {
            opening_hand_battlefield: true,
            zone_replacement: Some(
                ZoneReplacementRule::ExileOpposingNontokenCreatureDeathCreateToken(
                    Card::from_catalogue_id(5258),
                ),
            ),
            ..CardExtras::EMPTY
        },
        ..opener(3, 4)
    };
    const VICTIM: CardRules = CardRules {
        activated: &[ActivatedAbility::untargeted(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            &[Instruction::AddMana(ManaProduction::ChoiceStat {
                colors: 2,
                amount: &StatValue::Count(CountFilter {
                    subtype: Some("Zombie"),
                    ..CountFilter::battlefield(CastRelation::Opponent, CREATURE_KIND)
                }),
            })],
        )],
        ..opener(2, 2)
    };
    return_after_tokens(audit, &PROVIDER);
    for (token, sacrifice) in [(false, false), (true, false), (true, true)] {
        let mut t = Deal::new(&[
            "Grizzly Bears",
            "Rest in Peace",
            "Shock",
            "Doubling Season",
            "Doubling Season",
        ])
        .other(&["Hill Giant"])
        .rules("Grizzly Bears", &PROVIDER)
        .rules("Hill Giant", &VICTIM)
        .start(audit);
        t.resolve("Rest in Peace");
        t.pass(); // Resolve the triggered graveyard exile before the next enchantment.
        t.resolve("Doubling Season");
        t.resolve("Doubling Season");
        let victim = t.id("Hill Giant");
        if sacrifice {
            t.act(Action::Pass);
            t.pick(|a| matches!(a, Action::ActivateMana {card, ..} if *card == victim));
        } else {
            t.cast("Shock", Some(Target::Card(victim)));
            t.pass();
        }
        assert_eq!(t.kind(), K::ZoneReplacement);
        let effect = if token {
            ZoneReplacementKind::ExileCreateToken {
                source: t.game().object_ref(t.id("Grizzly Bears")),
            }
        } else {
            ZoneReplacementKind::Exile
        };
        t.act(Action::ChooseZoneReplacement { effect });
        if token {
            t.first(K::Replacement);
        }
        if sacrifice {
            t.act(Action::ChooseMana {
                production: [0, 4, 0, 0, 0, 0],
            });
            assert_eq!(t.game().state.players[P1.index()].mana[1], 4);
        }
        assert_eq!(t.game().object_view(victim).zone, Zone::Exile);
        assert_eq!(
            t.game().controlled_token_ids(P0).count(),
            if token { 4 } else { 0 }
        );
    }
    {
        // Both counter providers leave with the same event that creates the
        // Zombie. The order still belongs to the entering token's controller.
        let mut t = Deal::new(&[
            "Grizzly Bears",
            "Renata, Called to the Hunt",
            "Winding Constrictor",
            "Conclave Mentor",
            "Day of Judgment",
        ])
        .other(&["Hill Giant"])
        .rules("Grizzly Bears", &PROVIDER)
        .rules("Hill Giant", &VICTIM)
        .start(audit);
        t.resolve("Renata, Called to the Hunt");
        t.resolve("Winding Constrictor");
        t.resolve("Conclave Mentor");
        let old = t.game().object_ref(t.id("Winding Constrictor"));
        t.resolve("Day of Judgment");
        assert_eq!(t.kind(), K::Replacement);
        t.act(Action::ChooseReplacement {
            source: old,
            ability: 0,
        });
        let zombie = t.game().controlled_token_ids(P0).next().unwrap();
        assert_eq!(t.game().counter_count(zombie, CounterKind::PlusOne), 3);
    }
    {
        const GRANT: CardRules = CardRules {
            static_groups: &[
                StaticAbilityGroup {
                    line: 0,
                    first_layer: AbilityLayer::Rule,
                    fragments: &[StaticAbilityFragment::ControlledEntryUntapped(
                        CREATURE_KIND,
                    )],
                },
                StaticAbilityGroup {
                    line: 1,
                    first_layer: AbilityLayer::Ability,
                    fragments: &[StaticAbilityFragment::GrantRiotToOtherControlledSubtype(
                        "Zombie",
                    )],
                },
            ],
            ..PROVIDER
        };
        const TAP: CardRules = CardRules {
            static_groups: &[StaticAbilityGroup {
                line: 0,
                first_layer: AbilityLayer::Rule,
                fragments: &[StaticAbilityFragment::OpponentEntryTapped(CREATURE_KIND)],
            }],
            ..opener(2, 2)
        };
        let mut t = Deal::new(&["Grizzly Bears", "Day of Judgment"])
            .other(&["Hill Giant"])
            .rules("Grizzly Bears", &GRANT)
            .rules("Hill Giant", &TAP)
            .start(audit);
        let tap = t.game().object_ref(t.id("Hill Giant"));
        t.resolve("Day of Judgment");
        assert_eq!(t.kind(), K::EntryReplacement);
        t.act(Action::ChooseEntryReplacement {
            source: tap,
            intrinsic: false,
        });
        assert_eq!(t.kind(), K::EntryRiot);
        t.act(Action::ChooseEntryRiot { counter: true });
        let zombie = t.game().controlled_token_ids(P0).next().unwrap();
        assert!(!t.game().object_view(zombie).tapped);
        assert_eq!(t.game().counter_count(zombie, CounterKind::PlusOne), 1);
    }
}
