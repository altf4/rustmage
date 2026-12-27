pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::GrowPlayerCreatures {
                players: PlayerSet::Controller,
                power: 1,
                toughness: 1,
            },
            Instruction::IfKicked { skip: 1 },
            Instruction::GrowPermanentGroup {
                filters: &[BattlefieldFilter {
                    kinds: 1,
                    relation: 0,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: Some("Zombie"),
                    max_mana: u32::MAX,
                }],
                power: 2,
                toughness: 2,
            },
        ],
    ),
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            generic: 0,
            colored: [0, 0, 1, 0, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
