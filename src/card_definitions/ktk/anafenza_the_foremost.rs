pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND,
            other: true,
            tapped: true,
            ..ObjectTarget::YOURS
        })),
        program: &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::PlusOne,
            1,
        )],
    }],
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::ExileOpponentCreatureCards),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
