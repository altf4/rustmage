pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 6),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::GREEN),
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::REACH,
        }],
    )],
    ..CardRules::EMPTY
};
