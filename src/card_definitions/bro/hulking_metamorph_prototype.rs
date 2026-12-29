pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    extras: &CardExtras {
        prototype_parent: Some(Card(6788)),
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
                base: Some((3, 3)),
                ..CopyExceptions::NONE
            },
            ..EntryCopyOptions::DEFAULT
        }),
        ..CardExtras::EMPTY
    },
    ..super::card_6788::RULES
};
