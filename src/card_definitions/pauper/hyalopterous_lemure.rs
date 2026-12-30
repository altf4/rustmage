pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::ZERO),
        &[
            Instruction::grow(Subject::Source, -1, 0),
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::FLYING,
            },
        ],
    )],
    ..CardRules::EMPTY
};
