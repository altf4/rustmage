pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::attacks(&[Instruction::Mobilize {
        token: Card(5255),
        amount: AmountValue::Fixed(1),
    }])],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
