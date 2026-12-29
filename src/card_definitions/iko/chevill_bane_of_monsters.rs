use crate::engine::Zone;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::Upkeep,
                relation: CastRelation::You,
                guard: StepGuard::OpponentControlsNoCounter(CounterKind::Bounty),
            },
            targets: one(TargetRule::opposing_permanent(1 | PLANESWALKER_KIND)),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::Bounty,
                1,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                relation: CastRelation::Opponent,
                counters: DepartureCounters::Kind(CounterKind::Bounty),
                destinations: &[Zone::Graveyard],
                ..DepartureRule::ANY
            }),
            targets: TargetPlan::NONE,
            program: &[Instruction::gain_life(3), Instruction::draw(1)],
        },
    ],
    ..CardRules::EMPTY
};
