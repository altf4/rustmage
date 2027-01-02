pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CastFromHand(&TriggerCondition::SpellCast {
            relation: CastRelation::Any,
            filter: CastFilter::Any,
            ordinal: None,
        }),
        &[Instruction::ExileCastSpellThenCastSharedType],
    )],
    ..CardRules::EMPTY
};
