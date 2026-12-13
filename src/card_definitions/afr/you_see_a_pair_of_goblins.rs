pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Charge Them",
            targets: TargetPlan::NONE,
            program: &[Instruction::GrowPlayerCreatures {
                players: PlayerSet::Controller,
                power: 2,
                toughness: 0,
            }],
        },
        SpellMode {
            text: "Befriend Them",
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(5324),
                amount: 2,
                tapped: false,
            }],
        },
    ]),

    ..CardRules::EMPTY
};
