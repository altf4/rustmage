pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Red])),
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::PROTECTION_RED,
        }],
    )],
    ..CardRules::EMPTY
};
