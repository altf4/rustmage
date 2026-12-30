pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::CreateTokensAttacking {
            token: Card(5237),
            amount: AmountValue::Fixed(1),
            tapped: true,
        },
    ])],
    ..CardRules::EMPTY
};
