pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::AnyOf(&[CastFilter::Noncreature, CastFilter::Subtype("Dragon")]),
            ordinal: None,
        },
        &[Instruction::grow(Subject::Source, 2, 0)],
    )],
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        adventure_identity: Some("Runescale Stormbrood // Chilling Screech"),
        omen_spell: Some(Card(5231)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
