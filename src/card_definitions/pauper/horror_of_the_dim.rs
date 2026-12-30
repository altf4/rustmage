pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::BLUE),
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::HEXPROOF,
        }],
    )],
    ..CardRules::EMPTY
};
