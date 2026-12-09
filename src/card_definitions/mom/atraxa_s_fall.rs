// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::Union(&[
                object(16 | 32),
                TargetRule::Filtered {
                    base: &object(0),
                    predicate: &TargetPredicate::Kinds(256),
                },
            ]),
            TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::Keyword(Keywords::FLYING),
            },
        ])),
        &[Instruction::Destroy],
    ),
    ..CardRules::EMPTY
};
