pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 9),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Ward,
            targets: TargetPlan::NONE,
            program: &[Instruction::counter_unless_pay(CounterSubject::Related, 2)],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::put_counters(Subject::Source, CounterKind::Stun, 3),
                Instruction::draw(3),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Subtype("Turtle"),
                ordinal: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::Untap(Subject::Source)],
        },
    ],
    ..CardRules::EMPTY
};
