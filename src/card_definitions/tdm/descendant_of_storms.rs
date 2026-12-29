pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::may_pay(
            &[ResolutionCost::mana(ManaCost::with_symbols(
                1,
                &[ChoiceColor::White],
            ))],
            1,
        ),
        Instruction::Endure {
            recipient: EndureRecipient::Source,
            amount: AmountValue::Fixed(1),
            token: Card(5243),
        },
    ])],
    ..CardRules::EMPTY
};
