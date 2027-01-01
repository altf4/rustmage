pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    extras: &CardExtras {
        tribute: Some(6),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersTributeUnpaid,
        targets: one(TargetRule::OTHER_CREATURE),
        program: &[
            Instruction::If {
                guard: StepGuard::SourceCreature,
                skip: 2,
            },
            Instruction::may_if(OptionalCondition::TargetGroupsPresent(&[0]), 1),
            Instruction::FightSource,
        ],
    }],
    ..CardRules::EMPTY
};
