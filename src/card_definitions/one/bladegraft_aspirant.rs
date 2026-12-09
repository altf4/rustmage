const EQUIPMENT_SPELL_REDUCTION: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::Subtype("Equipment"),
    amount: SpellReductionAmount::Fixed(1),
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::MENACE,
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CostReduction(
                0,
                EQUIPMENT_SPELL_REDUCTION,
            )],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::EquipmentAbilityTargetReduction(1)],
        },
    ],
    extras: &CardExtras {
        cost_reductions: &[EQUIPMENT_SPELL_REDUCTION],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
