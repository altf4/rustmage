pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Foil Their Scheme",
            targets: one(TargetRule::Spell),
            program: &[Instruction::Counter],
        },
        SpellMode {
            text: "Learn Their Secrets",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Draw(PlayerSet::Controller, 2),
                Instruction::Discard(PlayerSet::Controller, 2),
            ],
        },
    ]),

    ..CardRules::EMPTY
};
