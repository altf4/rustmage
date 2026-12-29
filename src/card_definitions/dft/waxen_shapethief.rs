// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 0),
    keywords: Keywords::FLASH,
    extras: &CardExtras {
        entry_copy: Some(EntryCopySpec {
            filters: &[BattlefieldFilter {
                kinds: CREATURE_KIND | ARTIFACT_KIND,
                ..BattlefieldFilter::YOURS
            }],
            optional: true,
        }),
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::cycling(generic(2))],
    ..CardRules::EMPTY
};
