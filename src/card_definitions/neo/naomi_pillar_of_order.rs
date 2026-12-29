pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::NONE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(
                StatValue::ControlsEachPermanentType(ARTIFACT_KIND | ENCHANTMENT_KIND),
                1,
            ),
            event: &TriggerCondition::SelfEntersOrAttacks,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card(7493), 1)],
    }],
    ..CardRules::EMPTY
};
