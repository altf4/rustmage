pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            guard: StepGuard::at_most(StatValue::ControllerHandSize, 0),
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::DiscardRandom(PlayerSet::DamagedPlayer, 1)],
    }],
    ..CardRules::EMPTY
};
