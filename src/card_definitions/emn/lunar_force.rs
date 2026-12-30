// Typed rules from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            filter: CastFilter::Any,
            relation: CastRelation::Opponent,
            ordinal: None,
        },
        &[Instruction::SacrificeSource, Instruction::CounterRelated],
    )],
    ..CardRules::EMPTY
};
