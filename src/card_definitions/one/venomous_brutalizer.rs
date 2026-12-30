pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may_pay(
            &[ResolutionCost::mana(ManaCost::with_symbols(
                1,
                &[ChoiceColor::Green],
            ))],
            1,
        ),
        Instruction::Proliferate(AmountValue::Fixed(1)),
    ])],
    extras: &CardExtras {
        toxic: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
