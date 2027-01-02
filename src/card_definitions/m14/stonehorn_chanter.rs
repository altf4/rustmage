pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::White])),
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::VIGILANCE.union(Keywords::LIFELINK),
        }],
    )],
    ..CardRules::EMPTY
};
