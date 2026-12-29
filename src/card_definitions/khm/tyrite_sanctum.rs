pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(generic(2)),
            one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Legendary,
            }),
            &[
                Instruction::AddCreatureTypes {
                    subject: Subject::Targets,
                    types: &["God"],
                },
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            ],
        ),
        ActivatedAbility::battlefield(
            ActivationCost::mana_and_tap(generic(4)).with_self_sacrifice(),
            one(TargetRule::Filtered {
                base: &TargetRule::PERMANENT,
                predicate: &TargetPredicate::Subtype("God"),
            }),
            &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::Indestructible,
                1,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
