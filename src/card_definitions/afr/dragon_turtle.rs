pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::up_to(1, TargetRule::OPPOSING_CREATURE),
        program: &[
            Instruction::TapSourceAndTargets,
            Instruction::PreventNextControllerUntap(Subject::Source),
            Instruction::PreventNextControllerUntap(Subject::Targets),
        ],
    }],

    ..CardRules::EMPTY
};
