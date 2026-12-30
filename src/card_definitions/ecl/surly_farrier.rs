pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::TAP,
            one(TargetRule::YOUR_CREATURE),
            &[
                Instruction::grow(Subject::Targets, 1, 1),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::VIGILANCE,
                },
            ],
        )
    }],
    ..CardRules::EMPTY
};
