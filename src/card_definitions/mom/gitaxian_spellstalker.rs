// Directly authored from the pinned Oracle and XMage implementation.
const PROWESS: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::SpellCast {
        relation: CastRelation::You,
        filter: CastFilter::Noncreature,
        ordinal: None,
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::grow(Subject::Source, 1, 1)],
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    deck_limit: None,
    keywords: Keywords::TRAMPLE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Ward,
            targets: TargetPlan::NONE,
            program: &[Instruction::counter_unless_pay(CounterSubject::Related, 2)],
        },
        PROWESS,
        PROWESS,
    ],
    ..CardRules::EMPTY
};
