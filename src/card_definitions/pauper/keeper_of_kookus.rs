pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::RED),
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::PROTECTION_RED,
        }],
    )],
    ..CardRules::EMPTY
};
