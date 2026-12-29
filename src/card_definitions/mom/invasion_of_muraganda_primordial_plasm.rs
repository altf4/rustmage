// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        transforming_double_face: true,
        battle_defense: 6,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::YOUR_CREATURE),
            TargetSpec::up_to(1, TargetRule::OPPOSING_CREATURE),
        ]),
        program: &[
            Instruction::SelectGroup(0),
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::Fight {
                source: 0,
                recipient: 1,
            },
        ],
    }],
    ..CardRules::EMPTY
};
