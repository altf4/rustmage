pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::DISCARD),
                ..ActivationCost::ZERO
            },
            &[
                Instruction::grow(Subject::Source, 1, 0),
                Instruction::GrantKeywords {
                    subject: Subject::Source,
                    keywords: Keywords::MENACE,
                },
            ],
        )
    }],
    ..CardRules::EMPTY
};
