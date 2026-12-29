pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 3),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green])),
        &[Instruction::GrantKeywords {
            subject: Subject::Source,
            keywords: Keywords::TRAMPLE,
        }],
    )],
    ..CardRules::EMPTY
};
