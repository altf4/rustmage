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
                    generic: 1,
                    colored: [0, 0, 1, 0, 0, 0],
                },
                skip: 1,
            },
            Instruction::DiscardRandom(PlayerSet::Targeted, 1),
        ],
    }],
    ..CardRules::EMPTY
};
