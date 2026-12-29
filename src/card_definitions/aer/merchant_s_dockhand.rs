pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::TapXPermanents,
                filter: SacrificeFilter::ARTIFACT,
            }),
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Blue]))
        },
        &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
            LibraryLook::Amount(AmountValue::ChosenX),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::Any,
                optional: false,
                reveal: false,
                remainder: LibraryRemainder::BottomAny,
            },
        ))],
    )],
    ..CardRules::EMPTY
};
