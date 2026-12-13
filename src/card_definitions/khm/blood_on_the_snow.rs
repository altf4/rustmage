const RETURN: Instruction = Instruction::ChooseGraveyardPermanentReturnAtMost {
    kinds: 1 | 64,
    amount: AmountValue::SnowManaSpent,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Creatures",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MoveBattlefield {
                    filters: &[BattlefieldFilter {
                        kinds: 1,
                        relation: -1,
                        nonland: false,
                        tapped: None,
                        without: Keywords::NONE,
                        subtype: None,
                        max_mana: u32::MAX,
                    }],
                    exile: false,
                },
                RETURN,
            ],
        },
        SpellMode {
            text: "Planeswalkers",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MoveBattlefield {
                    filters: &[BattlefieldFilter {
                        kinds: 64,
                        relation: -1,
                        nonland: false,
                        tapped: None,
                        without: Keywords::NONE,
                        subtype: None,
                        max_mana: u32::MAX,
                    }],
                    exile: false,
                },
                RETURN,
            ],
        },
    ]),
    extras: &CardExtras {
        snow: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
