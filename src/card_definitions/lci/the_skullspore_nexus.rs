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
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDepartureBatch(DepartureRule {
            nontoken: true,
            ..DepartureRule::YOUR_CREATURE_DIES
        }),
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateSizedTokenFromDeathBatchPower { token: Card(5572) }],
    }],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        cycling: false,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::double_power(Subject::Targets)],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
