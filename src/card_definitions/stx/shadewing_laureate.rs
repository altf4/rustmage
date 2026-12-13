use rustmage_core::engine::Zone;
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
            kinds: 1,
            relation: CastRelation::You,
            keywords: Keywords::FLYING,
            subject: DepartureSubject::Other,
            destinations: &[Zone::Graveyard],
            ..DepartureRule::ANY
        }),
        targets: one(TargetRule::creature_you_control()),
        program: &[Instruction::PutCounters {
            subject: Subject::Targets,
            kind: CounterKind::PlusOne,
            amount: 1,
        }],
    }],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost {
            generic: 0,
            colored: [2, 0, 1, 0, 0, 0],
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
