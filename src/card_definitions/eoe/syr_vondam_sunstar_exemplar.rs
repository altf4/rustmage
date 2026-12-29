const DEATH_OR_EXILE: &[crate::engine::Zone] =
    &[crate::engine::Zone::Graveyard, crate::engine::Zone::Exile];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::VIGILANCE.union(Keywords::MENACE),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                kinds: CREATURE_KIND,
                relation: CastRelation::You,
                subject: DepartureSubject::Other,
                destinations: DEATH_OR_EXILE,
                ..DepartureRule::ANY
            }),
            targets: TargetPlan::NONE,
            program: &[
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
                Instruction::gain_life(1),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                subject: DepartureSubject::SelfOnly,
                destinations: DEATH_OR_EXILE,
                minimum_power: Some(4),
                ..DepartureRule::ANY
            }),
            targets: TargetPlan::up_to(1, TargetRule::NONLAND_PERMANENT),
            program: &[Instruction::DESTROY],
        },
    ],
    ..CardRules::EMPTY
};
