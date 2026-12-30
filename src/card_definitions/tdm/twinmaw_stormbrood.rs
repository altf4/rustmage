pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    triggers: &[TriggeredAbility::enters(&[Instruction::gain_life(5)])],
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        adventure_identity: Some("Twinmaw Stormbrood // Charring Bite"),
        omen_spell: Some(Card(5235)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
