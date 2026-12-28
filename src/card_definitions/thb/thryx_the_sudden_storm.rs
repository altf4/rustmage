const REDUCTION: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::ManaValueMinimum {
        filter: &CastFilter::Any,
        minimum: 5,
    },
    turn: CostTurn::Any,
    guard: StepGuard::Always,
    amount: SpellReductionAmount::Fixed(1),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::FLASH.union(Keywords::FLYING),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::CostReduction(REDUCTION),
            StaticAbilityFragment::SpellsCastByControllerUncounterableAtLeast(5),
        ],
    }],
    ..CardRules::EMPTY
};
