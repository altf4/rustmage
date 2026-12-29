// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target opponent reveals their hand. You choose a nonland permanent card from it. That player discards that card.",
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::RevealHandDiscard {
                excluded_kinds: LAND_KIND | INSTANT_OR_SORCERY,
            }],
        },
        SpellMode {
            text: "Earthbend 2.",
            targets: one(TargetRule::your_permanent(LAND_KIND)),
            program: &[
                Instruction::AnimateEarthbendTargets,
                Instruction::RegisterEarthbendReturn,
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
            ],
        },
    ]),
    ..CardRules::EMPTY
};
