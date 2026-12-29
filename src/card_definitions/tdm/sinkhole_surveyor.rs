pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::lose_life(1),
        Instruction::Endure {
            recipient: EndureRecipient::Source,
            amount: AmountValue::Fixed(1),
            token: Card(5243),
        },
    ])],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
