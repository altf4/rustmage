// Pinned Oracle and XMage: choose one complete mode at announcement.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy target creature with power 4 or greater.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::PowerAtLeast(4),
            }),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Draw a card.",
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(1)],
        },
    ]),
    ..CardRules::EMPTY
};
