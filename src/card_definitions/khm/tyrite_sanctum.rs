const TAP: ActivatedAbility = ActivatedAbility::TAP_COLORLESS;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        TAP,
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(2))
            },
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Legendary,
            }),
            program: &[
                Instruction::AddCreatureTypes {
                    subject: Subject::Targets,
                    types: &["God"],
                },
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            ],
            ..TAP
        },
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(generic(4))
            },
            targets: one(TargetRule::Filtered {
                base: &TargetRule::PERMANENT,
                predicate: &TargetPredicate::Subtype("God"),
            }),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::Indestructible,
                1,
            )],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
