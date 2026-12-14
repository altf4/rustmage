const CREATURES: &[BattlefieldFilter] = &[BattlefieldFilter {
    kinds: 1,
    relation: -1,
    nonland: false,
    tapped: None,
    without: Keywords::NONE,
    subtype: None,
    max_mana: u32::MAX,
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfKicked { skip: 2 },
            Instruction::DamageBattlefield {
                filters: CREATURES,
                players: None,
                amount: 2,
            },
            Instruction::Skip(1),
            Instruction::DamageBattlefield {
                filters: CREATURES,
                players: None,
                amount: 1,
            },
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            colored: [0, 0, 0, 1, 0, 0],
            generic: 0,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
