// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::BlankOpposingNamedLands,
            StaticAbilityFragment::LandMana {
                recipients: LandManaRecipients::OpposingSourceChosenName,
                production: ManaProduction::any_color(1),
            },
        ],
    }],
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::NonbasicLandCardName),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
