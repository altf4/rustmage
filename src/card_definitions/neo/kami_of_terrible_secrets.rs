pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(
                StatValue::ControlsEachPermanentType(ARTIFACT_KIND | ENCHANTMENT_KIND),
                1,
            ),
            event: &TriggerCondition::SelfEnters,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1), Instruction::gain_life(1)],
    }],
    ..CardRules::EMPTY
};
