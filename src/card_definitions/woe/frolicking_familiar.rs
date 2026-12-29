pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::InstantSorcery,
            ordinal: None,
        },
        &[Instruction::grow(Subject::Source, 1, 1)],
    )],
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        adventure_identity: Some("Frolicking Familiar // Blow Off Steam"),
        adventure_spell: Some(Card(5210)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
