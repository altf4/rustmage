// Directly authored from the pinned Oracle and XMage implementation.
const PROWESS: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::SpellCast {
        relation: CastRelation::You,
        filter: CastFilter::Noncreature,
        ordinal: None,
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::Grow {
        subject: Subject::Source,
        power: 1,
        toughness: 1,
    }],
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    deck_limit: None,
    keywords: Keywords::TRAMPLE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Ward,
            targets: TargetPlan::NONE,
            program: &[Instruction::CounterUnlessPay {
                cost: generic(2),
                subject: CounterSubject::Related,
                exile: false,
                unpaid_skip: 0,
            }],
        },
        PROWESS,
        PROWESS,
    ],
    ..CardRules::EMPTY
};
