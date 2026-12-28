const OPPONENT_DRAW_REDUCTION: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::Any,
    amount: SpellReductionAmount::Stat {
        value: StatValue::OpponentCardsDrawnThisTurn,
        factor: 1,
    },
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};

const FLASH_AND_DISCOUNT: &[StaticAbilityGroup] = &[
    StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CastTiming(CastFilter::Any)],
    },
    StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(
            OPPONENT_DRAW_REDUCTION,
        )],
    },
];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 6),
    static_groups: FLASH_AND_DISCOUNT,
    ..CardRules::EMPTY
};
