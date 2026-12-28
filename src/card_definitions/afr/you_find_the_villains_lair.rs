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
            program: &[Instruction::draw(2), Instruction::discard(2)],
        },
    ]),

    ..CardRules::EMPTY
};
