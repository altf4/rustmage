pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::GrowPlayerCreatures {
                players: PlayerSet::Controller,
                power: 1,
                toughness: 0,
            },
            Instruction::GrantControlledCreaturesThisTurn(Keywords::HASTE),
        ],
    }],
    extras: &CardExtras {
        foretell_cost: Some(ManaCost {
            generic: 4,
            colored: [0, 0, 0, 1, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
