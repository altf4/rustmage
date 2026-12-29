pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),

    activated: &[ActivatedAbility {
        guard: ActivationGuard::OwnUpkeep,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            one(TargetRule::CREATURE),
            &[
                Instruction::grow(Subject::Targets, 3, 3),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::TRAMPLE,
                },
            ],
        )
    }],
    ..CardRules::EMPTY
};
