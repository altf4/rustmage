pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[
            Instruction::RememberCount(AmountValue::TargetSpellManaValue(0)),
            Instruction::Counter,
            Instruction::ScheduleStepWithCount {
                step: TriggerStep::Main1,
                relation: CastRelation::You,
                ability: 0,
            },
        ],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::add_mana(
            ManaUnit::Combination,
            AmountValue::MovedCount,
        )],
    )],
    ..CardRules::EMPTY
};
