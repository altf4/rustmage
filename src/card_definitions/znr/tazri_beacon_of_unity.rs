const PARTY_DISCOUNT: SpellReduction = SpellReduction {
    source_only: true,
    filter: CastFilter::Any,
    amount: SpellReductionAmount::Stat {
        value: StatValue::PartySize,
        factor: 1,
    },
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};

const fn payment(blue: u32, black: u32, red: u32, green: u32) -> ManaCost {
    ManaCost {
        colored: [0, blue, black, red, green, 0],
        generic: 2 * (4 - blue - black - red - green),
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 6),
    extras: &CardExtras {
        cost_reductions: &[PARTY_DISCOUNT],
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(0, PARTY_DISCOUNT)],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 8,
            mana_component: true,
            alternatives: &[
                payment(1, 0, 0, 0),
                payment(0, 1, 0, 0),
                payment(0, 0, 1, 0),
                payment(0, 0, 0, 1),
                payment(1, 1, 0, 0),
                payment(1, 0, 1, 0),
                payment(1, 0, 0, 1),
                payment(0, 1, 1, 0),
                payment(0, 1, 0, 1),
                payment(0, 0, 1, 1),
                payment(1, 1, 1, 0),
                payment(1, 1, 0, 1),
                payment(1, 0, 1, 1),
                payment(0, 1, 1, 1),
                payment(1, 1, 1, 1),
            ],
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::SelectLibraryTo(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                look: 6,
                count: LibrarySelectionCount::Fixed(2),
                filter: LibrarySelectionFilter::AnyOf(&[
                    LibrarySelectionFilter::Subtype("Cleric"),
                    LibrarySelectionFilter::Subtype("Rogue"),
                    LibrarySelectionFilter::Subtype("Warrior"),
                    LibrarySelectionFilter::Subtype("Wizard"),
                    LibrarySelectionFilter::Subtype("Ally"),
                ]),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomRandom,
            },
            look: LibraryLook::Fixed(6),
            destination: LibraryPickDestination::Hand,
            public: false,
            maximum_mana_value: None,
        })],
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
