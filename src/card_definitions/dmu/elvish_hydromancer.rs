pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfKicked,
        targets: one(TargetRule::creature_you_control()),
        program: &[Instruction::CreateCopyToken {
            subject: Subject::Targets,
            amount: 1,
        }],
    }],
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            colored: [0, 1, 0, 0, 0, 0],
            generic: 3,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
