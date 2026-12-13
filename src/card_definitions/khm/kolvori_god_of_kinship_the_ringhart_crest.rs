const THREE: StatValue = StatValue::AtLeast {
    value: &StatValue::LegendaryCreaturesYouControl,
    minimum: 3,
};
const GROWTH: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: THREE,
    stats: Stats {
        power: 4,
        toughness: 2,
    },
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::SourceConditionalKeywords {
                condition: THREE,
                keywords: Keywords::VIGILANCE,
            },
            StaticAbilityFragment::ScalingModifier(0, GROWTH),
        ],
    }],
    extras: &CardExtras {
        scaling_modifiers: &[GROWTH],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            mana_component: true,
            generic: 1,
            colored: [0, 0, 0, 0, 1, 0],
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::SelectLibraryTo(LibrarySelectionEffect {
            spec: LibrarySelectionSpec {
                look: 0,
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::AllOf(&[
                    LibrarySelectionFilter::Kinds(1),
                    LibrarySelectionFilter::Legendary,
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
        exhaust: false,
        cycling: false,
    }],
    ..CardRules::EMPTY
};
