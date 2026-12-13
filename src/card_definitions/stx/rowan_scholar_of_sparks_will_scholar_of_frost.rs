const REDUCTION: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::InstantSorcery,
    amount: SpellReductionAmount::Fixed(1),
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};

const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::CostReduction(0, REDUCTION)],
}];

const fn loyalty(
    delta: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            loyalty: Some(delta),
            ..ActivationCost::ZERO
        },
        targets,
        program,
        sorcery: true,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 2,
        static_ability_groups: GROUPS,
        cost_reductions: &[REDUCTION],
        ..CardExtras::EMPTY
    },
    static_groups: GROUPS,
    activated: &[
        loyalty(
            1,
            TargetPlan::NONE,
            &[
                Instruction::IfAmountAtLeast {
                    value: AmountValue::Stat(StatValue::CardsDrawnThisTurn),
                    minimum: 3,
                    skip: 2,
                },
                Instruction::DamagePlayers(PlayerSet::Opponent, 3),
                Instruction::Skip(1),
                Instruction::DamagePlayers(PlayerSet::Opponent, 1),
            ],
        ),
        loyalty(
            -4,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card::from_catalogue_id(8987))],
        ),
    ],
    ..CardRules::EMPTY
};
