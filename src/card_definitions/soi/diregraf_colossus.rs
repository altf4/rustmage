pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        entry_counter_rules: &[EntryCounterRule {
            guard: StepGuard::Always,
            amount: EntryCounterAmount::Stat(StatValue::Count(CountFilter {
                subtype: Some("Zombie"),
                ..CountFilter::in_your_graveyard(0)
            })),
        }],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Subtype("Zombie"),
            ordinal: None,
        },
        &[Instruction::create_tapped_tokens(
            Card::from_catalogue_id(5258),
            1,
        )],
    )],
    ..CardRules::EMPTY
};
