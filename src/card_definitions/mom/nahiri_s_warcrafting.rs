// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            object(1 | 64),
            TargetRule::Filtered {
                base: &object(0),
                predicate: &TargetPredicate::Kinds(256),
            },
        ])),
        &[
            Instruction::DamageForExcess(AmountValue::Fixed(5)),
            Instruction::RememberExcessDamage,
            Instruction::SelectLibrary(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Any,
                    optional: true,
                    reveal: false,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::Amount(AmountValue::RememberedCount),
                destination: LibraryPickDestination::ExilePlayThisTurn,
                public: false,
                maximum_mana_value: None,
            }),
        ],
    ),
    ..CardRules::EMPTY
};
