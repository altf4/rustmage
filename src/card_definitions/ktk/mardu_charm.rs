pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Mardu Charm deals 4 damage to target creature.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::damage(4)],
        },
        SpellMode::untargeted(
            "Create two 1/1 white Warrior creature tokens. They gain first strike until end of turn.",
            &[
                Instruction::CreateTokensScaledRememberEntrants {
                    token: Card::from_catalogue_id(15994),
                    amount: AmountValue::Fixed(2),
                    tapped: false,
                },
                Instruction::GrantRememberedCreatures(Keywords::FIRST_STRIKE),
            ],
        ),
        SpellMode {
            text: "Target opponent reveals their hand. You choose a noncreature, nonland card from it. That player discards that card.",
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::RevealHandDiscard {
                excluded_kinds: CREATURE_KIND | LAND_KIND,
            }],
        },
    ]),
    ..CardRules::EMPTY
};
