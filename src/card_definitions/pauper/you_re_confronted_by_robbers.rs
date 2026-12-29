pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Stall for Time — Tap up to three target creatures.",
            targets: TargetPlan::up_to(3, TargetRule::CREATURE),
            program: &[Instruction::Tap(Subject::Targets)],
        },
        SpellMode {
            text: "Call for Aid — Create three 1/1 white Soldier creature tokens.",
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card::from_catalogue_id(5318), 3)],
        },
    ]),
    ..CardRules::EMPTY
};
