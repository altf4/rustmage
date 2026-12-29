pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5246),
        1,
    )])],
    extras: &CardExtras {
        adventure_identity: Some("Gingerbread Hunter // Puny Snack"),
        adventure_spell: Some(Card(5219)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
