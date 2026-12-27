pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Creatures you control get +2/+0 until end of turn.",
            targets: TargetPlan::NONE,
            program: &[Instruction::GrowPlayerCreatures {
                players: PlayerSet::Controller,
                power: 2,
                toughness: 0,
            }],
        },
        SpellMode {
            text: "Creatures you control get +0/+2 until end of turn.",
            targets: TargetPlan::NONE,
            program: &[Instruction::GrowPlayerCreatures {
                players: PlayerSet::Controller,
                power: 0,
                toughness: 2,
            }],
        },
    ]),
    ..CardRules::EMPTY
};
