// Complete Oracle behavior, checked against pinned XMage.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Rewrite the Past",
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Union(&[
                    TargetRule::in_your_graveyard(1),
                    TargetRule::Filtered {
                        base: &TargetRule::in_your_graveyard(0),
                        predicate: &TargetPredicate::Subtype("Spacecraft"),
                    },
                ]),
                min: 1,
                max: 2,
            }),
            program: &[Instruction::ReturnAllTargetsToHand],
        },
        SpellMode {
            text: "Repair the Timeline",
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::RevealTargetHandExileNonland],
        },
    ]),
    ..CardRules::EMPTY
};
