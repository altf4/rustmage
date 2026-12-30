pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(generic(3)),
        &[
            Instruction::Tap(Subject::Source),
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::INDESTRUCTIBLE,
            },
        ],
    )],
    ..CardRules::EMPTY
};
