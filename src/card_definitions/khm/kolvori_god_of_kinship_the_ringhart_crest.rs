const THREE: StatValue = StatValue::AtLeast {
    value: &StatValue::LegendaryCreaturesYouControl,
    minimum: 3,
};
const GROWTH: ScalingModifier = ScalingModifier::source(THREE, 4, 2);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::VIGILANCE).when(THREE),
            ),
            StaticAbilityFragment::ScalingModifier(GROWTH),
        ],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green]))
        },
        &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
            LibraryLook::Fixed(6),
            LibrarySelectionSpec {
                count: LibrarySelectionCount::Fixed(1),
                filter: LibrarySelectionFilter::AllOf(&[
                    LibrarySelectionFilter::Kinds(CREATURE_KIND),
                    LibrarySelectionFilter::Legendary,
                ]),
                optional: true,
                reveal: true,
                remainder: LibraryRemainder::BottomRandom,
            },
        ))],
    )],
    ..CardRules::EMPTY
};
