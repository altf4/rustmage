pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                life: 2,
                ..ActivationCost::ZERO
            },
            &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::FLYING,
            }],
        ),
        ActivatedAbility::untargeted(
            ActivationCost {
                life: 2,
                ..ActivationCost::ZERO
            },
            &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::VIGILANCE,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
