pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[
            Instruction::ChooseColor,
            Instruction::GrantChosenColorProtection(Subject::Targets),
        ],
    }],
    ..CardRules::EMPTY
};
