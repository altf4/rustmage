pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Blue])),
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::HEXPROOF,
        }],
    )],
    ..CardRules::EMPTY
};
