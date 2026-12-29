pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::OTHER_CREATURE),
            program: &[Instruction::EXILE_LINKED],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::SelfLeaves,
            &[Instruction::ReturnLinkedExileToBattlefield],
        ),
    ],
    ..CardRules::EMPTY
};
