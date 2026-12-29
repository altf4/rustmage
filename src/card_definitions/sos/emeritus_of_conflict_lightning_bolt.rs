// Whole-card typed Oracle behavior; complete XMage source pinned beside this file.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FIRST_STRIKE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Any,
            ordinal: Some(3),
        },
        &[Instruction::PrepareSource],
    )],
    extras: &CardExtras {
        prepared_spell: Some(Card(5358)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
