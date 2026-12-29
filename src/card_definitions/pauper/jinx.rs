pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::LAND),
        &[
            Instruction::SetTargetBasicLandTypeUntilCleanup,
            Instruction::schedule_next(TriggerStep::Upkeep, 0),
        ],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
