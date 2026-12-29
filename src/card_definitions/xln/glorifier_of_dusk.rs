const GRANT: ActivatedAbility = ActivatedAbility::untargeted(
    ActivationCost {
        life: 2,
        ..ActivationCost::ZERO
    },
    &[],
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[
        ActivatedAbility {
            program: &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::FLYING,
            }],
            ..GRANT
        },
        ActivatedAbility {
            program: &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::VIGILANCE,
            }],
            ..GRANT
        },
    ],
    ..CardRules::EMPTY
};
