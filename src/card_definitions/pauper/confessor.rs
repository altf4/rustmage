pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Discarded {
            relation: CastRelation::Any,
            one_or_more: false,
        },
        &[Instruction::may(1), Instruction::gain_life(1)],
    )],
    ..CardRules::EMPTY
};
