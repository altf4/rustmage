// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FIRST_STRIKE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::Any,
            filter: CastFilter::Noncreature,
            ordinal: None,
        },
        &[Instruction::LoseLife(
            PlayerSet::CastingPlayer,
            AmountValue::Fixed(2),
        )],
    )],
    ..CardRules::EMPTY
};
