pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(CREATURE_KIND | LAND_KIND | ARTIFACT_KIND)),
        &[
            Instruction::may(1),
            Instruction::TapOrUntap,
            Instruction::schedule_next(TriggerStep::Upkeep, 0),
        ],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Reflexive,
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
