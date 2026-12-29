pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::Filtered {
                base: &object(PLANESWALKER_KIND),
                predicate: &TargetPredicate::ActivatedThisTurn,
            },
            TargetRule::Object(ObjectTarget {
                kinds: 1,
                tapped: true,
                ..ObjectTarget::ANY
            }),
        ])),
        &[Instruction::DESTROY],
    ),
    extras: &CardExtras {
        has_convoke: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
