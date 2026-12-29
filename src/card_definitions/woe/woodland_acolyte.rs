pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::draw(1)])],
    extras: &CardExtras {
        adventure_identity: Some("Woodland Acolyte // Mend the Wilds"),
        adventure_spell: Some(Card(5209)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
