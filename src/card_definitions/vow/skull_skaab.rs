pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::Exploit],
        },
        TriggeredAbility {
            condition: TriggerCondition::ControlledCreatureExploitsNontoken,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                token: Card(5258),
                amount: 1,
                tapped: false,
            }],
        },
    ],
    ..CardRules::EMPTY
};
