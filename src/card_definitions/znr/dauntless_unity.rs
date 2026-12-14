pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfKicked { skip: 2 },
            Instruction::GrowPlayerCreatures {
                players: PlayerSet::Controller,
                power: 2,
                toughness: 1,
            },
            Instruction::Skip(1),
            Instruction::GrowPlayerCreatures {
                players: PlayerSet::Controller,
                power: 1,
                toughness: 1,
            },
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            colored: [1, 0, 0, 0, 0, 0],
            generic: 1,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
