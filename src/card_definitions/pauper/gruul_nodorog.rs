pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::RED),
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::MENACE,
        }],
    )],
    ..CardRules::EMPTY
};
