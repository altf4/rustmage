pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(3, &[])),
        &[Instruction::Grow {
            subject: Subject::Source,
            amount: AmountValue::SourcePower,
            power: 1,
            toughness: 0,
        }],
    )],
    ..CardRules::EMPTY
};
