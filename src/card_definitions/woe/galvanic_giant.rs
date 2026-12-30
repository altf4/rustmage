pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::ManaValueMinimum {
                filter: &CastFilter::Any,
                minimum: 5,
            },
            ordinal: None,
        },
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[
            Instruction::Tap(Subject::Targets),
            Instruction::put_counters(Subject::Targets, CounterKind::Stun, 1),
        ],
    }],
    extras: &CardExtras {
        adventure_identity: Some("Galvanic Giant // Storm Reading"),
        adventure_spell: Some(Card(5194)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
