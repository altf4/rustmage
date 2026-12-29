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
        StaticAbilityFragment::CostReduction(DISCOUNT),
        StaticAbilityFragment::ControlledKeywordSpellsUncounterable(Keywords::FLASH),
    ],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLASH,
    static_groups: FLASH_RULES,
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost::with_symbols(0, &[ChoiceColor::Blue, ChoiceColor::Black]),
            ManaCost::with_symbols(0, &[ChoiceColor::Blue; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
