pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::Endure {
        recipient: EndureRecipient::Source,
        amount: AmountValue::Fixed(1),
        token: Card(5243),
    }])],
    ..CardRules::EMPTY
};
