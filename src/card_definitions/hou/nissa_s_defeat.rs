// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::Filtered {
                base: &object(2),
                predicate: &TargetPredicate::Subtype("Forest"),
            },
            TargetRule::Filtered {
                base: &object(96),
                predicate: &TargetPredicate::Colors(1 << 4),
            },
        ])),
        &[
            Instruction::IfLiveTarget {
                predicate: LiveTargetPredicate::KindsWithSubtype {
                    kinds: 64,
                    subtype: "Nissa",
                },
                skip: 3,
            },
            Instruction::DESTROY,
            Instruction::draw(1),
            Instruction::Skip(1),
            Instruction::DESTROY,
        ],
    ),
    ..CardRules::EMPTY
};
