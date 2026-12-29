pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::any_color(1),
            quality: &ManaQuality::restricted(ManaRestriction::SpellSubtypeAny(&["Mount"])),
        })]),
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(3)),
            &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                LibraryLook::Fixed(1),
                LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Subtype("Mount"),
                    optional: true,
                    reveal: true,
                    remainder: LibraryRemainder::OptionalBottom,
                },
            ))],
        ),
    ],
    ..CardRules::EMPTY
};
