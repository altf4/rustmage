pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::enters(&[Instruction::gain_life(3)])],
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        adventure_identity: Some("Sagu Wildling // Roost Seek"),
        omen_spell: Some(Card(5229)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
