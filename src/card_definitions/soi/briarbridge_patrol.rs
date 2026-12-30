pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SourceDealtDamageToOneOrMoreCreatures,
            &[Instruction::investigate(Card::from_catalogue_id(5296), 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(StatValue::CluesSacrificedThisTurn, 3),
                event: &TriggerCondition::EACH_END_STEP,
            },
            &[Instruction::PutHandCreature],
        ),
    ],
    ..CardRules::EMPTY
};
