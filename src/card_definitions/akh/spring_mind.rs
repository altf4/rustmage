// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    extras: &CardExtras {
        split_faces: Some([
            Card::from_catalogue_id(17708),
            Card::from_catalogue_id(17709),
        ]),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
