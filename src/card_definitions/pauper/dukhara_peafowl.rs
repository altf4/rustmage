pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::BLUE),
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::FLYING,
        }],
    )],
    ..CardRules::EMPTY
};
