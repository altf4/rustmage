// Authored directly from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Counter target creature or legendary spell unless its controller pays {3}.",
            targets: one(TargetRule::CreatureOrLegendarySpell),
            program: &[Instruction::counter_unless_pay(CounterSubject::Targets, 3)],
        },
        SpellMode {
            text: "Target creature gets -5/-0 until end of turn.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::grow(Subject::Targets, -5, 0)],
        },
    ]),
    ..CardRules::EMPTY
};
