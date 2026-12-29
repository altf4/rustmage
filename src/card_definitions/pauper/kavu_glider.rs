pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::WHITE),
            &[Instruction::grow(Subject::Source, 0, 1)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::BLUE),
            &[Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::FLYING,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
