pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Smash It",
            targets: one(object(16)),
            program: &[Instruction::Destroy],
        },
        SpellMode {
            text: "Lift the Curse",
            targets: one(object(32)),
            program: &[Instruction::Destroy],
        },
        SpellMode {
            text: "Steal Its Eyes",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::create_tokens(Card::from_catalogue_id(5302), 1),
                Instruction::VentureIntoDungeon(&[
                    Card::from_catalogue_id(8693),
                    Card::from_catalogue_id(8694),
                    Card::from_catalogue_id(8695),
                ]),
            ],
        },
    ]),

    ..CardRules::EMPTY
};
