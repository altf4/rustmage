pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    extras: &CardExtras {
        entry_copy: Some(EntryCopySpec {
            filters: &[],
            optional: true,
        }),
        entry_copy_options: Some(&EntryCopyOptions {
            source: EntryCopySource::GraveyardCreatureUnlinked,
            name: None,
            exceptions: CopyExceptions {
                base: Some((4, 4)),
                add_colors: colors::BLACK,
                add_zombie_subtype: true,
                ..CopyExceptions::NONE
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
