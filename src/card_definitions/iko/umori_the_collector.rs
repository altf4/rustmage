const DISCOUNT: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::SourceChosenCardType,
    amount: SpellReductionAmount::Fixed(1),
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};
const CHOSEN: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::CostReduction(0, DISCOUNT)],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    static_groups: CHOSEN,
    extras: &CardExtras {
        companion: Some(CompanionCondition::SharedNonlandType),
        entry_choice: Some(EntryChoiceKind::AnyCardType),
        cost_reductions: &[DISCOUNT],
        static_ability_groups: CHOSEN,
        cost_alternatives: &[
            ManaCost {
                colored: [0, 0, 1, 0, 1, 0],
                generic: 2,
            },
            ManaCost {
                colored: [0, 0, 2, 0, 0, 0],
                generic: 2,
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
