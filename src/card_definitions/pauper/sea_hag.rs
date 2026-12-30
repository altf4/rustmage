pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[TriggeredAbility::enters(&[Instruction::grow_group(
        BattlefieldGroup::OPPOSING_CREATURES,
        -4,
        0,
    )])],
    extras: &CardExtras {
        adventure_identity: Some("Sea Hag // Aquatic Ingress"),
        adventure_spell: Some(Card(16551)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
