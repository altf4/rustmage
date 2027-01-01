pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy target monocolored creature.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::ColorCount(ColorCount::Exactly(1)),
            }),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Destroy target artifact or enchantment.",
            targets: one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
            program: &[Instruction::DESTROY],
        },
        SpellMode::untargeted(
            "Draw two cards, then discard a card.",
            &[Instruction::draw(2), Instruction::discard(1)],
        ),
    ]),
    ..CardRules::EMPTY
};
