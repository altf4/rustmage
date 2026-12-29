pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::Endure {
        recipient: EndureRecipient::Source,
        amount: AmountValue::Fixed(1),
        token: Card(5243),
    }])],
    keywords: Keywords::LIFELINK,
    ..CardRules::EMPTY
};
