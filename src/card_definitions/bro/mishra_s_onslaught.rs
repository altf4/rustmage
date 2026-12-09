pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Create two Soldiers",
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(6973),
                amount: 2,
                tapped: false,
            }],
        },
        SpellMode {
            text: "Give your creatures +2/+0",
            targets: TargetPlan::NONE,
            program: &[Instruction::GrowPlayerCreatures {
                players: PlayerSet::Controller,
                power: 2,
                toughness: 0,
            }],
        },
    ]),
    ..CardRules::EMPTY
};
