pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: one(TargetRule::Player {
            opponent_only: false,
        }),
        program: &[
            Instruction::MayPayMana {
                cost: ManaCost {
                    generic: 0,
                    colored: [0, 0, 1, 0, 0, 0],
                },
                skip: 1,
            },
            Instruction::Discard(PlayerSet::Targeted, AmountValue::Fixed(1)),
        ],
    }],
    ..CardRules::EMPTY
};
