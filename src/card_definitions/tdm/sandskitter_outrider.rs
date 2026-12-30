pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::Endure {
        recipient: EndureRecipient::Source,
        amount: AmountValue::Fixed(2),
        token: Card(5326),
    }])],
    keywords: Keywords::MENACE,
    ..CardRules::EMPTY
};
