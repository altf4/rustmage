pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    extras: &CardExtras {
        entry_copy: Some(EntryCopySpec {
            filters: &[BattlefieldFilter {
                kinds: 1 | PLANESWALKER_KIND,
                relation: 0,
                nonland: false,
                tapped: None,
                without: Keywords::NONE,
                subtype: None,
                max_mana: u32::MAX,
            }],
            optional: true,
        }),
        entry_copy_options: Some(&EntryCopyOptions {
            source: EntryCopySource::BattlefieldWithTypeCounters(&[
                TypeEntryCounter {
                    kinds: 1,
                    kind: CounterKind::PlusOne,
                    amount: 1,
                },
                TypeEntryCounter {
                    kinds: PLANESWALKER_KIND,
                    kind: CounterKind::Loyalty,
                    amount: 1,
                },
            ]),
            exceptions: CopyExceptions {
                remove_legendary: true,
                ..CopyExceptions::NONE
            },
            ..EntryCopyOptions::DEFAULT
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
