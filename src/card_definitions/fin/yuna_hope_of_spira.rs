const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::OwnTurnSourceAndKindCreatureWard {
        kinds: 32,
        keywords: Keywords::TRAMPLE.union(Keywords::LIFELINK),
        ward: 0,
    }],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    static_groups: GROUPS,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::Ward),
            targets: TargetPlan::NONE,
            program: &[Instruction::CounterUnlessPayCosts {
                subject: CounterSubject::Related,
                costs: &[ResolutionCost {
                    mana: generic(2),
                    ..ResolutionCost::FREE
                }],
                exile: false,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::End,
                relation: CastRelation::You,
                guard: StepGuard::Always,
            },
            targets: TargetPlan::up_to(1, TargetRule::in_your_graveyard(32)),
            program: &[Instruction::return_targets(
                ReturnSpec::YOUR_CONTROL.with_counter(CounterKind::Finality, 1),
            )],
        },
    ],
    ..CardRules::EMPTY
};
