pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    keywords: Keywords::CHANGELING.union(Keywords::REACH),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            event: &TriggerCondition::SelfEnters,
            guard: StepGuard::at_least(
                StatValue::Count(CountFilter::in_your_graveyard(CREATURE_KIND)),
                3,
            ),
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::gain_life(5)],
    }],
    ..CardRules::EMPTY
};
