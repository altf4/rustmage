pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(StatValue::GRAVEYARD_CARDS, 7),
            event: &TriggerCondition::SelfEnters,
        },
        targets: TargetPlan::up_to(1, TargetRule::NONLAND_PERMANENT),
        program: &[Instruction::RETURN_TO_HAND],
    }],
    keywords: Keywords::MENACE,
    ..CardRules::EMPTY
};
