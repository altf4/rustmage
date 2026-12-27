// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    keywords: Keywords::FLYING
        .union(Keywords::TRAMPLE)
        .union(Keywords::HASTE),
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::ExileSelfDeathWithCounters {
            kind: CounterKind::Egg,
            amount: 3,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ExiledWithCounterAtOwnersUpkeep(CounterKind::Egg),
        targets: TargetPlan::NONE,
        program: &[Instruction::RemoveExileSourceCounterThenReturn(
            CounterKind::Egg,
        )],
    }],
    ..CardRules::EMPTY
};
