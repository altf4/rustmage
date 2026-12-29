const CONTROLLED: BattlefieldFilter = BattlefieldFilter::YOURS;
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::CHANGELING,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[StaticAbilityFragment::Changeling],
    }],
    extras: &CardExtras {
        snow: true,
        entry_copy: Some(EntryCopySpec {
            filters: &[CONTROLLED],
            optional: true,
        }),
        entry_copy_options: Some(&EntryCopyOptions {
            source: EntryCopySource::BattlefieldWithCreatureCopyBonus {
                keywords: Keywords::CHANGELING,
                plus_one_counters: 2,
            },
            exceptions: CopyExceptions {
                add_legendary: true,
                add_snow: true,
                ..CopyExceptions::NONE
            },
            ..EntryCopyOptions::DEFAULT
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
