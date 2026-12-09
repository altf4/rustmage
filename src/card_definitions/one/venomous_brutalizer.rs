pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayMana {
                cost: ManaCost {
                    colored: [0, 0, 0, 0, 1, 0],
                    generic: 1,
                },
                skip: 1,
            },
            Instruction::Proliferate(AmountValue::Fixed(1)),
        ],
    }],
    extras: &CardExtras {
        toxic: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
