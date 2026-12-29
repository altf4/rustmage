// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target opponent reveals their hand. You choose a nonland permanent card from it. That player discards that card.",
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::RevealHandDiscard {
                excluded_kinds: 2 | 4 | 8,
            }],
        },
        SpellMode {
            text: "Earthbend 2.",
            targets: one(TargetRule::your_permanent(2)),
            program: &[
                Instruction::AnimateEarthbendTargets,
                Instruction::RegisterEarthbendReturn,
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
            ],
        },
    ]),
    ..CardRules::EMPTY
};
