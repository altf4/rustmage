pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy target blue or black noncreature permanent.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Filtered {
                    base: &TargetRule::permanent(0, TargetRelation::Any),
                    predicate: &TargetPredicate::WithoutKinds(CREATURE_KIND),
                },
                predicate: &TargetPredicate::Colors(colors::BLUE | colors::BLACK),
            }),
            program: &[Instruction::DESTROY],
        },
        SpellMode::untargeted(
            "Permanents you control can't be the targets of blue or black spells your opponents control this turn.",
            &[Instruction::ProhibitOpponentSpellTargetsByColorThisTurn(
                colors::BLUE | colors::BLACK,
            )],
        ),
    ]),
    ..CardRules::EMPTY
};
