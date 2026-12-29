// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::MENACE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::MinusOne,
                2,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                subtypes: &["Zombie"],
                relation: CastRelation::You,
                subject: DepartureSubject::Other,
                ..DepartureRule::DIES
            }),
            targets: TargetPlan::NONE,
            program: &[Instruction::LoseLife(
                PlayerSet::Opponent,
                AmountValue::Fixed(1),
            )],
        },
    ],
    ..CardRules::EMPTY
};
