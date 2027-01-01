use super::*;

#[path = "../support/bestow.rs"]
mod bestow;

const BODY: CardRules = opener(3, 4);

#[test]
fn distinct_damage_occurrences_reconstruct_each_choice_with_its_original_address() {
    const TARGET: TargetSpec = TargetSpec::one(TargetRule::Grouped {
        base: &TargetRule::CREATURE,
        constraint: TargetGroupConstraint::DistinctOccurrences,
    });
    const DAMAGE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Groups(&[TARGET; 3]),
            &[Instruction::DamageByGroupAmounts {
                amounts: &[2, 3, 4],
                exile_if_dies: Some(DamageExile::Creatures),
            }],
        ),
        ..CardRules::EMPTY
    };
    let mut audit = Audit::default();
    let mut t = Deal::new(&["Divination"])
        .other(&["Grizzly Bears", "Bear Cub", "Hill Giant"])
        .rules("Divination", &DAMAGE)
        .rules("Grizzly Bears", &BODY)
        .rules("Bear Cub", &BODY)
        .rules("Hill Giant", &BODY)
        .start(&mut audit);
    t.announce("Divination");
    t.target_card("Hill Giant");
    t.reject(Action::ChooseTarget {
        target: t.target("Hill Giant"),
    });
    t.target_card("Grizzly Bears");
    t.reject(Action::ChooseTarget {
        target: t.target("Grizzly Bears"),
    });
    t.target_card("Bear Cub");
    t.finish_payment();
    t.pass();
    assert_eq!(t.game().object_view(t.id("Hill Giant")).damage, 2);
    assert_eq!(t.game().object_view(t.id("Grizzly Bears")).damage, 3);
    assert_eq!(t.game().object_view(t.id("Bear Cub")).zone, Zone::Exile);
    audit.check(&[K::Targets]);
}

pub(super) fn exercise(audit: &mut Audit) {
    bestow_with_x(audit);
    dom_green::exercise(audit);
    super::grn_black::exercise(audit);
    loyalty_copy_retargets(audit);
    order_copies_of_resolution_casts(audit);
    choose_one_permanent_counter(audit);
    sacrifice_or_life(audit);
    // These declarations all change either what can be targeted or the
    // remaining cost clauses. Carry each choice through actual payment.
    for (name, answer) in [
        ("Cinder Strike", Action::ChooseBlight { pay: true }),
        ("Cruel Alliance", Action::ChooseTeamwork { pay: true }),
        ("Light 'Em Up", Action::ChooseCasualty { pay: true }),
        ("Molten Exhale", Action::ChooseCastBehold { pay: true }),
        (
            "Into the Flood Maw",
            Action::ChooseGift {
                beneficiary: Some(P1),
            },
        ),
    ] {
        let mut t = Deal::new(&[name, "Grizzly Bears", "Bear Cub", "Shivan Dragon"])
            .other(&["Hill Giant"])
            .rules("Grizzly Bears", &BODY)
            .rules("Bear Cub", &BODY)
            .rules("Hill Giant", &BODY)
            .start(audit);
        t.announce(name);
        t.act(answer);
        t.target_card("Hill Giant");
        t.finish_payment();
        if name == "Light 'Em Up" {
            t.until(K::Retarget);
            t.first(K::Retarget);
        }
    }
    for (name, answer) in [
        ("Manifold Mouse", Action::ChooseOffspring { pay: true }),
        ("Vineshaper Prodigy", Action::ChooseKicker { pay: true }),
        ("Archangel of Wrath", Action::ChooseKickerCosts { slots: 3 }),
    ] {
        let mut t = Deal::new(&[name]).start(audit);
        t.announce(name);
        t.act(answer);
        t.finish_payment();
    }
    {
        let mut t = Deal::new(&["Farsight Ritual"]).start(audit);
        t.announce("Farsight Ritual");
        t.pick(|a| matches!(a, Action::ChooseBargain { sacrifice: Some(_) }));
        t.finish_payment();
    }
    {
        let mut t = Deal::new(&["Celestial Reunion", "Grizzly Bears", "Bear Cub"]).start(audit);
        t.announce("Celestial Reunion");
        t.pick(|a| {
            matches!(
                a,
                Action::ChooseBeholdType {
                    creature_type: Some(_)
                }
            )
        });
        t.act(Action::ChooseX { value: 2 });
        t.finish_payment();
    }
    {
        let mut t = Deal::new(&["Defiler of Dreams", "Fog Bank"]).start(audit);
        t.resolve("Defiler of Dreams");
        t.announce("Fog Bank");
        t.act(Action::ChooseDefiler { pay: true });
        t.finish_payment();
    }
    {
        let mut t = Deal::new(&["Raiding Schemes", "Fog Bank", "Fog Bank", "Divination"])
            .rules("Fog Bank", &BODY)
            .start(audit);
        t.resolve("Raiding Schemes");
        t.announce("Divination");
        t.act(Action::ChooseConspire { pay: true });
        t.finish_payment();
    }
}

fn choose_one_permanent_counter(audit: &mut Audit) {
    let walker = "Teyo, the Shieldmage";
    let mut t = Deal::new(&["Tuktuk Rubblefort", walker, "Soul Diviner"]).start(audit);
    t.resolve("Tuktuk Rubblefort");
    t.resolve(walker);
    t.resolve("Soul Diviner");
    let walker = t.id(walker);
    let diviner = t.id("Soul Diviner");
    let loyalty_before = t.game().counter_count(walker, CounterKind::Loyalty);
    t.announce_ability("Soul Diviner", 0);
    let object = t.game().object_ref(walker);
    t.act(Action::ChooseCreatureCounterCost {
        object,
        counter: CounterKind::Loyalty,
    });
    t.finish_payment();
    assert!(t.game().object_view(diviner).tapped);
    assert_eq!(
        t.game().counter_count(walker, CounterKind::Loyalty),
        loyalty_before - 1
    );
}

fn loyalty_copy_retargets(audit: &mut Audit) {
    const NEXT_COPY: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::CopyNextInstantSorceryOrLoyalty { ability: 0 }],
        ),
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::DelayedInstantSorceryOrLoyalty,
            targets: TargetPlan::NONE,
            program: &[Instruction::CopyCapturedSpellOrActivatedAbility { amount: 2 }],
        }],
        ..CardRules::EMPTY
    };
    let walker = "Chandra, Dressed to Kill";
    let mut t = Deal::new(&["Opt", walker])
        .rules("Opt", &NEXT_COPY)
        .start(audit);
    t.resolve(walker);
    t.resolve("Opt");
    t.announce_ability(walker, 0);
    t.act(Action::ChooseTarget {
        target: Target::Player(P1),
    });
    if t.game().legal_actions().contains(&Action::FinishTargets) {
        t.act(Action::FinishTargets);
    }
    t.finish_payment();
    t.until(K::Retarget);
    t.act(Action::SetStackTarget {
        index: 0,
        target: Target::Player(P0),
    });
    t.act(Action::FinishStackTargets);
    assert_eq!(t.kind(), K::Retarget);
    t.act(Action::FinishStackTargets);
    for _ in 0..3 {
        t.pass();
    }
    assert_eq!(t.game().state.players[P0.index()].life, 19);
    assert_eq!(t.game().state.players[P1.index()].life, 18);
}

fn order_copies_of_resolution_casts(audit: &mut Audit) {
    const SOURCE: &str = "Red Sun's Twilight";
    const fn graveyard_spell(kinds: u8) -> TargetRule {
        TargetRule::in_your_graveyard(kinds as u16)
    }
    const fn role(base: &'static TargetRule) -> TargetSpec {
        TargetSpec {
            rule: TargetRule::ManaValueAtMost {
                base,
                amount: AmountValue::ChosenX,
                maximum: None,
            },
            min: 0,
            max: 1,
        }
    }
    const FINALE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Groups(&[role(&graveyard_spell(8)), role(&graveyard_spell(4))]),
            &[
                Instruction::CastTargetedGraveyardFreeRemembering,
                Instruction::CopyRememberedResolutionSpells {
                    minimum_x: 10,
                    copies: 2,
                },
            ],
        ),
        extras: &CardExtras {
            x_symbols: 1,
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    const MILL: CardRules = spell(&[Instruction::mill(PlayerSet::Controller, 2)]);
    let mut t = Deal::new(&[SOURCE, "Opt"])
        .top(&["Shock", "Divination"])
        .rules(SOURCE, &FINALE)
        .rules("Opt", &MILL)
        .start(audit);
    t.resolve("Opt");
    t.announce(SOURCE);
    t.act(Action::ChooseX { value: 10 });
    t.target_card("Shock");
    t.target_card("Divination");
    t.finish_payment();
    t.pass();
    let shock = t.id("Shock");
    t.pick(
        |a| matches!(a, Action::CastExiledDuringResolution { object, .. } if object.card == shock),
    );
    t.act(Action::ChooseTarget {
        target: Target::Player(P1),
    });
    t.finish_payment();
    t.pick(|a| matches!(a, Action::CastExiledDuringResolution { .. }));
    t.finish_payment();
    t.act(Action::FinishResolutionCasts);
    t.first(K::SpellCopyOrder);
    t.first(K::Retarget);
    t.first(K::SpellCopyOrder);
    t.first(K::Retarget);
}

fn sacrifice_or_life(audit: &mut Audit) {
    const EFFECT: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            &[Instruction::DESTROY],
        ),
        extras: &CardExtras {
            additional_cost: Some(AdditionalCost {
                kind: EffectChoiceKind::SacrificeOrLife(5),
                filter: SacrificeFilter {
                    kinds: 1 | 32,
                    ..SacrificeFilter::ANY
                },
            }),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let mut t = Deal::new(&["Shock", "Grizzly Bears", "Bear Cub"])
        .rules("Shock", &EFFECT)
        .start(audit);
    t.resolve("Grizzly Bears");
    t.resolve("Bear Cub");
    t.announce("Shock");
    t.target_card("Bear Cub");
    t.act(Action::BeginOrderedCosts);
    let clause = t
        .game()
        .observe(P0)
        .cast_costs
        .unwrap()
        .clauses
        .iter()
        .position(|cost| cost.clause == CastCostClause::Additional)
        .unwrap() as u16;
    t.act(Action::ChooseCastCost { clause });
    let donor = t.game().object_ref(t.id("Grizzly Bears"));
    t.act(Action::ChooseAdditionalCost { object: donor });
    t.finish_payment();
    t.pass();
    assert_eq!(
        t.game().object_view(t.id("Grizzly Bears")).zone,
        Zone::Graveyard
    );
    assert_eq!(t.game().object_view(t.id("Bear Cub")).zone, Zone::Graveyard);
}

fn bestow_with_x(audit: &mut Audit) {
    let mut t = Deal::new(&["Grizzly Bears", "Ivy Elemental"])
        .rules("Grizzly Bears", &BODY)
        .rules("Ivy Elemental", &bestow::CREATURE)
        .rules("Awakened Awareness", &bestow::AURA)
        .start(audit);
    let card = t.id("Ivy Elemental");
    t.pick(|a| {
        matches!(
            a,
            Action::AnnouncePrintedManaAlternative {
                face: CastFace::Bestow,
                ..
            }
        )
    });
    t.act(Action::ChooseX { value: 2 });
    t.target_card("Grizzly Bears");
    t.pay();
    t.pass();
    assert_eq!(t.game().counter_count(card, CounterKind::PlusOne), 2);
    assert_eq!(
        t.game().object_view(card).attached_to,
        Some(t.game().object_ref(t.id("Grizzly Bears")))
    );
}

#[test]
fn colorless_hand_reveal_preserves_private_candidates_and_public_payment() {
    const REVEAL: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            &[Instruction::ExileTargetsAtMostRevealedCreaturePower],
        ),
        extras: &CardExtras {
            additional_cost: Some(AdditionalCost {
                kind: EffectChoiceKind::RevealCreatureCardWithColors(ColorCount::Exactly(0)),
                filter: SacrificeFilter::CREATURE,
            }),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    const TARGET: CardRules = opener(3, 4);
    let mut audit = Audit::default();
    {
        let revealed = "Kozilek's Shrieker";
        let mut t = Deal::new(&["Unsummon", revealed, "Hill Giant"])
            .other(&["Grizzly Bears"])
            .rules("Unsummon", &REVEAL)
            .rules("Grizzly Bears", &TARGET)
            .start(&mut audit);
        let card = t.game().object_ref(t.id(revealed));
        let target = t.id("Grizzly Bears");
        t.announce("Unsummon");
        t.target_card("Grizzly Bears");
        t.pay();
        t.first(K::CastCosts);
        assert_eq!(t.kind(), K::AdditionalCost);
        assert_eq!(
            t.game().observe(P0).additional_cost.unwrap().candidates,
            [card]
        );
        assert!(t.game().observe(P1).additional_cost.is_none());
        t.act(Action::ChooseAdditionalCost { object: card });
        assert!(t.game().observe(P1).known_hand.contains(&card));
        t.pass();
        assert_eq!(t.game().object_view(target).zone, Zone::Exile);
    }
    audit.check(&[K::CastCosts, K::AdditionalCost]);
}

#[test]
fn strive_and_untap_exchange_reconstruct_paid_and_dependent_targets() {
    const STRIVE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::up_to(usize::MAX, TargetRule::CREATURE),
            &[
                Instruction::Tap(Subject::Targets),
                Instruction::Untap(Subject::Targets),
            ],
        ),
        extras: &CardExtras {
            additional_target_mana: Some(ManaCost::with_symbols(2, &[ChoiceColor::Blue])),
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    const EXCHANGE: CardRules = CardRules {
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfBecomesUntapped,
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::Object(ObjectTarget {
                    nonland: true,
                    ..ObjectTarget::YOURS
                })),
                TargetSpec::one(TargetRule::Grouped {
                    base: &TargetRule::Object(ObjectTarget::OPPONENTS),
                    constraint: TargetGroupConstraint::SharesCardTypeWithGroup(0),
                }),
            ]),
            program: &[Instruction::may(1), Instruction::ExchangeControlTargets],
        }],
        ..BODY
    };
    let mut audit = Audit::default();
    let mut t = Deal::new(&["Divination", "Hill Giant", "Bear Cub"])
        .other(&["Grizzly Bears"])
        .rules("Divination", &STRIVE)
        .rules("Hill Giant", &EXCHANGE)
        .rules("Bear Cub", &BODY)
        .rules("Grizzly Bears", &BODY)
        .start(&mut audit);
    t.announce("Divination");
    t.target_card("Hill Giant");
    t.target_card("Grizzly Bears");
    t.act(Action::FinishTargets);
    t.finish_payment();
    t.pass();
    t.reject(Action::ChooseTarget {
        target: t.target(STARTER),
    });
    t.target_card("Bear Cub");
    t.target_card("Grizzly Bears");
    t.pass();
    t.act(Action::ChooseOptional { accept: true });
    assert_eq!(t.game().object_view(t.id("Bear Cub")).controller, P1);
    assert_eq!(t.game().object_view(t.id("Grizzly Bears")).controller, P0);
    audit.check(&[K::Targets, K::PayCosts]);
}
