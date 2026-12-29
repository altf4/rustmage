pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Green])),
        &[
            Instruction::PhyrexianActivationCost(ChoiceColor::Green),
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::TRAMPLE,
            },
        ],
    )],
    ..CardRules::EMPTY
};
