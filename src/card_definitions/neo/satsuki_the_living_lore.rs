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
        program: &[Instruction::put_group_counters(
            BattlefieldGroup::Matching(&[BattlefieldFilter {
                subtype: Some("Saga"),
                ..BattlefieldFilter::YOURS
            }]),
            CounterKind::Lore,
            1,
        )],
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
                            base: &TargetRule::your_permanent(32),
                            predicate: &TargetPredicate::Subtype("Saga"),
                        },
                        TargetRule::Filtered {
                            base: &TargetRule::YOUR_CREATURE,
                            predicate: &TargetPredicate::Kinds(32),
                        },
                    ])),
                    program: &[Instruction::RETURN_TO_HAND],
                },
                SpellMode {
                    text: "Return target Saga card from your graveyard.",
                    targets: one(TargetRule::Filtered {
                        base: &TargetRule::in_your_graveyard(0),
                        predicate: &TargetPredicate::Subtype("Saga"),
                    }),
                    program: &[Instruction::RETURN_TO_HAND],
                },
            ],
            counts: &[0, 1, 1],
            maximum: StatValue::Fixed(1),
        }],
    }],
    ..CardRules::EMPTY
};
