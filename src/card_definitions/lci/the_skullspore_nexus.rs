const REDUCTION: SpellReduction = SpellReduction {
    source_only: true,
    filter: CastFilter::Any,
    amount: SpellReductionAmount::CreaturePower {
        filter: CreatureFilter::YOURS,
        greatest: true,
    },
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
    static_groups: GROUPS,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::BattlefieldDepartureBatch(DepartureRule {
            nontoken: true,
            ..DepartureRule::YOUR_CREATURE_DIES
        }),
        &[Instruction::CreateSizedTokenFromDeathBatchPower { token: Card(5572) }],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(2))
        },
        one(TargetRule::CREATURE),
        &[Instruction::double_power(Subject::Targets)],
    )],
    ..CardRules::EMPTY
};
