// Direct typed behavior from the pinned Oracle and complete XMage sources.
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
            text: "Target creature gets -2/-2 until end of turn.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::grow(Subject::Targets, -2, -2)],
        },
    ]),
    ..CardRules::EMPTY
};
