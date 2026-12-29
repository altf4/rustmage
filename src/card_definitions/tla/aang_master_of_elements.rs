const fn discount(color: ChoiceColor) -> SpellReduction {
    SpellReduction {
        source_only: false,
        filter: CastFilter::Any,
        amount: SpellReductionAmount::ColoredStat {
            color,
            value: StatValue::Fixed(1),
            factor: 1,
        },
        turn: CostTurn::Any,
        guard: StepGuard::Always,
    }
}

const DISCOUNTS: &[SpellReduction] = &[
    discount(ChoiceColor::White),
    discount(ChoiceColor::Blue),
    discount(ChoiceColor::Black),
    discount(ChoiceColor::Red),
    discount(ChoiceColor::Green),
];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::CostReduction(DISCOUNTS[0]),
            StaticAbilityFragment::CostReduction(DISCOUNTS[1]),
            StaticAbilityFragment::CostReduction(DISCOUNTS[2]),
            StaticAbilityFragment::CostReduction(DISCOUNTS[3]),
            StaticAbilityFragment::CostReduction(DISCOUNTS[4]),
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::Any,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may_if(OptionalCondition::TransformableSource, 5),
            Instruction::TransformSource,
            Instruction::gain_life(4),
            Instruction::draw(4),
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 4),
            Instruction::damage_players(PlayerSet::Opponent, 4),
        ],
    }],
    ..CardRules::EMPTY
};
