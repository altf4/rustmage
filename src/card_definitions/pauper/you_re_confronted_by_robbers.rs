pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Stall for Time — Tap up to three target creatures.",
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Creature,
                min: 0,
                max: 3,
            }),
            program: &[Instruction::Tap],
        },
        SpellMode {
            text: "Call for Aid — Create three 1/1 white Soldier creature tokens.",
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(5318),
                amount: 3,
                tapped: false,
            }],
        },
    ]),
    ..CardRules::EMPTY
};
