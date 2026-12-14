const MAULING_DISCOUNT: SpellReduction = SpellReduction {
    source_only: true,
    filter: CastFilter::Any,
    amount: SpellReductionAmount::Fixed(1),
    turn: CostTurn::Any,
    guard: StepGuard::Expression {
        value: StatValue::Count(CountFilter {
            zone: CountZone::Battlefield,
            relation: 1,
            kind: 2,
            exclude: 0,
            subtype: None,
            basic: true,
            other: false,
            cards_only: false,
        }),
        minimum: None,
        maximum: Some(0),
    },
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Creature), &[Instruction::Destroy]),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(0, MAULING_DISCOUNT)],
    }],
    extras: &CardExtras {
        cost_reductions: &[MAULING_DISCOUNT],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
