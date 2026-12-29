pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[
            Instruction::discard_from(PlayerSet::Targeted, AmountValue::Fixed(1)),
            Instruction::ScheduleStep {
                step: TriggerStep::Upkeep,
                relation: CastRelation::Any,
                ability: 0,
            },
        ],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
