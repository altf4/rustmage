pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility::enters(&[Instruction::draw(1)])],
    extras: &CardExtras {
        adventure_identity: Some("Bilbo Baggins, Burglar // Take a Glance"),
        adventure_spell: Some(Card(5220)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
