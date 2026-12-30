pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::enters(&[Instruction::Endure {
        recipient: EndureRecipient::Source,
        amount: AmountValue::Fixed(3),
        token: Card(5311),
    }])],
    keywords: Keywords::REACH,
    ..CardRules::EMPTY
};
