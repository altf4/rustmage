pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::may_pay(
            &[ResolutionCost::mana(ManaCost::with_symbols(
                1,
                &[ChoiceColor::Green],
            ))],
            1,
        ),
        Instruction::CreateTokensAttacking {
            token: Card(15989),
            amount: AmountValue::Fixed(1),
            tapped: true,
        },
    ])],
    ..CardRules::EMPTY
};
