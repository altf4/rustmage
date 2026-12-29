pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    triggers: &[TriggeredAbility::attacks(&[Instruction::Mobilize {
        token: Card(5255),
        amount: AmountValue::Fixed(3),
    }])],
    keywords: Keywords::VIGILANCE,
    ..CardRules::EMPTY
};
