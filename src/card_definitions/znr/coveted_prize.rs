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

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::search_required(SearchSpec {
                filter: SearchFilter::Any,
                maximum: 1,
                destination: SearchDestination::Hand,
                tapped: false,
                reveal: false,
            }),
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::PartySize),
                minimum: 4,
                skip: 1,
            },
            Instruction::CastFilteredHandFree(CastFilter::ManaValueMaximum {
                filter: &CastFilter::Any,
                maximum: 4,
            }),
        ],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(0, PARTY_DISCOUNT)],
    }],
    extras: &CardExtras {
        cost_reductions: &[PARTY_DISCOUNT],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
