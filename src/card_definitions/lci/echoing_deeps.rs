pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility::TAP_COLORLESS],
    extras: &CardExtras {
        entry_copy: Some(EntryCopySpec {
            filters: &[],
            optional: true,
        }),
        entry_copy_options: Some(&EntryCopyOptions {
            source: EntryCopySource::GraveyardLand { tapped: true },
            exceptions: CopyExceptions::CAVE,
            ..EntryCopyOptions::DEFAULT
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
