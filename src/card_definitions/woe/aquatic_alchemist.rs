pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::InstantSorceryOrdinal(1),
            ordinal: None,
        },
        &[Instruction::grow(Subject::Source, 2, 0)],
    )],
    extras: &CardExtras {
        adventure_identity: Some("Aquatic Alchemist // Bubble Up"),
        adventure_spell: Some(Card(5208)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
