const DISCOUNT: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::HasAnyKeyword(Keywords::FLASH),
    amount: SpellReductionAmount::Fixed(1),
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};
const FLASH_RULES: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[
        StaticAbilityFragment::CostReduction(0, DISCOUNT),
        StaticAbilityFragment::ControlledKeywordSpellsUncounterable(Keywords::FLASH),
    ],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLASH,
    static_groups: FLASH_RULES,
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost {
                colored: [0, 1, 1, 0, 0, 0],
                generic: 0,
            },
            ManaCost {
                colored: [0, 2, 0, 0, 0, 0],
                generic: 0,
            },
        ],
        cost_reductions: &[DISCOUNT],
        static_ability_groups: FLASH_RULES,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
