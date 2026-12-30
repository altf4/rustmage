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
    fragments: &[StaticAbilityFragment::CostReduction(REDUCTION)],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    static_groups: GROUPS,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::up_to(1, TargetRule::CREATURE),
            &[Instruction::SetTargetCreatureBaseUntilNextTurn {
                power: 0,
                toughness: 2,
            }],
        ),
        ActivatedAbility::loyalty(-3, TargetPlan::NONE, &[Instruction::draw(2)]),
        ActivatedAbility::loyalty(
            -7,
            TargetPlan::up_to(5, TargetRule::PERMANENT),
            &[
                Instruction::ExileTargetsRememberControllers,
                Instruction::CreateTokensForRememberedControllers(Card::from_catalogue_id(8983)),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
