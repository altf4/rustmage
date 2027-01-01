pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(
            2,
            &[ChoiceColor::Blue, ChoiceColor::Red],
        )),
        &[
            Instruction::scry(1),
            Instruction::RevealTopRememberManaValue,
            Instruction::Grow {
                subject: Subject::Source,
                amount: AmountValue::MovedCount,
                power: 1,
                toughness: 0,
            },
        ],
    )],
    ..CardRules::EMPTY
};
