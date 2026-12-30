pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::WHITE),
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::VIGILANCE,
        }],
    )],
    ..CardRules::EMPTY
};
