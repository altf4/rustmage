// Authored from pinned Oracle and XMage sources; gated pending validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Red])),
            one(TargetRule::your_permanent(
                CREATURE_KIND | PLANESWALKER_KIND,
            )),
            &[
                Instruction::EXILE,
                Instruction::SelectLibrary(LibrarySelectionEffect {
                    spec: LibrarySelectionSpec {
                        count: LibrarySelectionCount::Fixed(1),
                        filter: LibrarySelectionFilter::Kinds(CREATURE_KIND | PLANESWALKER_KIND),
                        optional: false,
                        reveal: true,
                        remainder: LibraryRemainder::BottomRandom,
                    },
                    look: LibraryLook::UntilKinds(CREATURE_KIND | PLANESWALKER_KIND),
                    destination: LibraryPickDestination::Battlefield,
                    public: true,
                    maximum_mana_value: None,
                }),
            ],
        )
    }],
    ..CardRules::EMPTY
};
