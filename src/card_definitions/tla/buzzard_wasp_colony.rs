// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::may_sacrifice(SacrificeFilter::ARTIFACT_OR_CREATURE, 1),
            Instruction::draw(1),
        ]),
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                counters: DepartureCounters::Any,
                ..DepartureRule::YOUR_OTHER_CREATURE_DIES
            }),
            &[Instruction::PutSavedCounters {
                from: TriggerObject::Event,
                subject: Subject::Source,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
