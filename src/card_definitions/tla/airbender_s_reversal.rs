// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy target attacking creature.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Attacking,
            }),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Airbend target creature you control.",
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::AirbendTargets],
        },
    ]),
    ..CardRules::EMPTY
};
