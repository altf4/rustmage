pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ModifyPlayerCreatures {
            players: PlayerSet::Controller,
            power: 2,
            toughness: 1,
            keywords: Keywords::NONE,
        }],
    ),
    extras: &CardExtras {
        foretell_cost: Some(ManaCost {
            colored: [1, 0, 0, 0, 0, 0],
            generic: 2,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
