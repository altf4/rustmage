pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted(
            "Look Around — Mill three cards. You may put a permanent card from among them into your hand. You gain 3 life.",
            &[
                Instruction::mill(PlayerSet::Controller, 3),
                Instruction::may_recover_milled(MilledFilter::Permanent),
                Instruction::gain_life(3),
            ],
        ),
        SpellMode {
            text: "Bring Down — Destroy target creature with flying.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Keyword(Keywords::FLYING),
            }),
            program: &[Instruction::DESTROY],
        },
    ]),
    ..CardRules::EMPTY
};
