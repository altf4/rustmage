pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::CreateTokensAttacking {
            token: Card::from_catalogue_id(7804),
            amount: AmountValue::Fixed(2),
            tapped: true,
        },
    ])],
    ..CardRules::EMPTY
};
