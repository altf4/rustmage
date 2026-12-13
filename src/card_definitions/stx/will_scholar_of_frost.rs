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
        starting_loyalty: 4,
        static_ability_groups: GROUPS,
        cost_reductions: &[REDUCTION],
        ..CardExtras::EMPTY
    },
    static_groups: GROUPS,
    activated: &[
        loyalty(
            1,
            TargetPlan::Single(TargetSpec {
                rule: TargetRule::Creature,
                min: 0,
                max: 1,
            }),
            &[Instruction::SetTargetCreatureBaseUntilNextTurn {
                power: 0,
                toughness: 2,
            }],
        ),
        loyalty(
            -3,
            TargetPlan::NONE,
            &[Instruction::Draw(PlayerSet::Controller, 2)],
        ),
        loyalty(
            -7,
            TargetPlan::Single(TargetSpec {
                rule: object(0),
                min: 0,
                max: 5,
            }),
            &[
                Instruction::ExileTargetsRememberControllers,
                Instruction::CreateTokensForRememberedControllers(Card::from_catalogue_id(8983)),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
