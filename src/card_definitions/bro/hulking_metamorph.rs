pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    extras: &CardExtras {
        prototype: Some(Card(6955)),
        entry_copy: Some(EntryCopySpec {
            filters: &[BattlefieldFilter {
                kinds: CREATURE_KIND | ARTIFACT_KIND,
                ..BattlefieldFilter::YOURS
            }],
            optional: true,
        }),
        entry_copy_options: Some(&EntryCopyOptions {
            exceptions: CopyExceptions {
                add_card_types: CREATURE_KIND | ARTIFACT_KIND,
                base: Some((7, 7)),
                ..CopyExceptions::NONE
            },
            ..EntryCopyOptions::DEFAULT
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
