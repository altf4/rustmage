pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::DOUBLE_STRIKE,
    triggers: &[TriggeredAbility::enters(&[Instruction::draw(1)])],
    extras: &CardExtras {
        prototype: Some(Card(6951)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
