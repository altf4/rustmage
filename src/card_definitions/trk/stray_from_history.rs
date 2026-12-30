// Complete Oracle behavior, checked against pinned XMage.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Rewrite the Past",
            targets: TargetPlan::between(
                1,
                2,
                TargetRule::Union(&[
                    TargetRule::in_your_graveyard(CREATURE_KIND),
                    TargetRule::Filtered {
                        base: &TargetRule::in_your_graveyard(0),
                        predicate: &TargetPredicate::Subtype("Spacecraft"),
                    },
                ]),
            ),
            program: &[Instruction::RETURN_TO_HAND],
        },
        SpellMode {
            text: "Repair the Timeline",
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::RevealTargetHandExileNonland],
        },
    ]),
    ..CardRules::EMPTY
};
