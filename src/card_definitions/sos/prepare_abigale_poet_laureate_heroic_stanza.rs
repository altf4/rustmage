// Complete typed Oracle behavior; see paired source provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::put_counters(
            Subject::Targets,
            CounterKind::PlusOne,
            1,
        )],
    ),
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(1, &[ChoiceColor::Black])],
        prepared_identity: Some("@prepare/abigale_poet_laureate_heroic_stanza"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
