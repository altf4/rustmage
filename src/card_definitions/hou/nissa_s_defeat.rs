// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::Filtered {
                base: &TargetRule::LAND,
                predicate: &TargetPredicate::Subtype("Forest"),
            },
            TargetRule::Filtered {
                base: &object(ENCHANTMENT_KIND | PLANESWALKER_KIND),
                predicate: &TargetPredicate::Colors(colors::GREEN),
            },
        ])),
        &[
            Instruction::IfLiveTarget {
                predicate: LiveTargetPredicate::KindsWithSubtype {
                    kinds: PLANESWALKER_KIND,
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
