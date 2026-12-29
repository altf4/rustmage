const GREEN_MANA: ActivatedAbility = ActivatedAbility::TAP_GREEN;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        GREEN_MANA,
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Green]))
            },
            program: &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                LibraryLook::Fixed(4),
                LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Kinds(CREATURE_KIND),
                    optional: true,
                    reveal: true,
                    remainder: LibraryRemainder::BottomRandom,
                },
            ))],
            ..GREEN_MANA
        },
    ],
    ..CardRules::EMPTY
};
