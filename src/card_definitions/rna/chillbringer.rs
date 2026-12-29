pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[
            Instruction::Tap(Subject::Targets),
            Instruction::PreventNextControllerUntap(Subject::Targets),
        ],
    }],

    ..CardRules::EMPTY
};
