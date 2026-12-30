// Full Oracle/XMage reviewed; Ward uses the shared resolution-cost route.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Ward,
        &[Instruction::CounterRelatedUnlessDiscard { alternative: None }],
    )],
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        adventure_identity: Some("Scavenger Regent // Exude Toxin"),
        omen_spell: Some(Card(5230)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
