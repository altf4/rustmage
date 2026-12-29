pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::AtStep {
            step: TriggerStep::Draw,
            relation: CastRelation::Any,
        },
        &[
            Instruction::may_for(PlayerSet::Active, 2),
            Instruction::Draw(PlayerSet::Active, AmountValue::Fixed(1)),
            Instruction::IncreaseSpellGenericCostThisTurn(PlayerSet::Active, 2),
        ],
    )],
    ..CardRules::EMPTY
};
