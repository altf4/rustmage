pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::enters(&[Instruction::discard_from(
        PlayerSet::Opponent,
        AmountValue::Fixed(1),
    )])],
    extras: &CardExtras {
        adventure_spell: Some(Card(5561)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
