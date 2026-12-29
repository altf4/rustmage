// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::may_sacrifice(SacrificeFilter::ARTIFACT_OR_CREATURE, 1),
                Instruction::draw(1),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                counters: DepartureCounters::Any,
                ..DepartureRule::YOUR_OTHER_CREATURE_DIES
            }),
            targets: TargetPlan::NONE,
            program: &[Instruction::PutEventCounters {
                subject: Subject::Source,
            }],
        },
    ],
    ..CardRules::EMPTY
};
