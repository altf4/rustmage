const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentDrawLimit(1)],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost::loyalty(-2),
        program: &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
            LibraryLook::Fixed(4),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::ExcludingKinds(CREATURE_KIND | LAND_KIND),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomRandom,
            },
        ))],
        ..LOYALTY
    }],
    ..CardRules::EMPTY
};
