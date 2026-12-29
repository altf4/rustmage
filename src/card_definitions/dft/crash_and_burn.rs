// Full pinned Oracle and XMage: two distinct modes with independent target rules.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy target Vehicle.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::PERMANENT,
                predicate: &TargetPredicate::Subtype("Vehicle"),
            }),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Deal 6 damage to target creature or planeswalker.",
            targets: one(TargetRule::CREATURE_OR_PLANESWALKER),
            program: &[Instruction::damage(6)],
        },
    ]),
    ..CardRules::EMPTY
};
