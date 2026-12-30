pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::Opponent,
            filter: CastFilter::ManaValueMaximum {
                filter: &CastFilter::Any,
                maximum: 2,
            },
            ordinal: None,
        },
        &[Instruction::gain_life(2)],
    )],
    ..CardRules::EMPTY
};
