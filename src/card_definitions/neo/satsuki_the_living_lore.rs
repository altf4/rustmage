pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::NONE,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        sorcery: true,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
        targets: TargetPlan::NONE,
        program: &[Instruction::PutPermanentCountersScaled {
            filters: &[BattlefieldFilter {
                kinds: 0,
                relation: 0,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: Some("Saga"),
                max_mana: u32::MAX,
            }],
            kind: CounterKind::Lore,
            amount: AmountValue::Fixed(1),
        }],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::ModalUpToStat {
            modes: &[
                SpellMode {
                    text: "Choose no modes.",
                    targets: TargetPlan::NONE,
                    program: &[],
                },
                SpellMode {
                    text: "Return target Saga or enchantment creature you control.",
                    targets: one(TargetRule::Union(&[
                        TargetRule::Filtered {
                            base: &TargetRule::Object {
                                zone: TargetZone::Battlefield,
                                kinds: 32,
                                relation: 0,
                                other: false,
                                nonland: false,
                                tapped: false,
                                min_mana: 0,
                                max_mana: u32::MAX,
                            },
                            predicate: &TargetPredicate::Subtype("Saga"),
                        },
                        TargetRule::Filtered {
                            base: &TargetRule::creature_you_control(),
                            predicate: &TargetPredicate::Kinds(32),
                        },
                    ])),
                    program: &[Instruction::ReturnToHand],
                },
                SpellMode {
                    text: "Return target Saga card from your graveyard.",
                    targets: one(TargetRule::Filtered {
                        base: &TargetRule::Object {
                            zone: TargetZone::Graveyard,
                            kinds: 0,
                            relation: 0,
                            other: false,
                            nonland: false,
                            tapped: false,
                            min_mana: 0,
                            max_mana: u32::MAX,
                        },
                        predicate: &TargetPredicate::Subtype("Saga"),
                    }),
                    program: &[Instruction::ReturnToHand],
                },
            ],
            counts: &[0, 1, 1],
            maximum: StatValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};
