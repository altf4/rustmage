pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Counter target spell unless its controller pays {4}.",
            targets: one(TargetRule::SPELL),
            program: &[Instruction::counter_unless_pay(CounterSubject::Targets, 4)],
        },
        SpellMode {
            text: "Draw two cards.",
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(2)],
        },
    ]),
    ..CardRules::EMPTY
};
