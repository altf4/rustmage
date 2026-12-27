// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    extras: &CardExtras {
        split_faces: Some([
            Card::from_catalogue_id(11622),
            Card::from_catalogue_id(11623),
        ]),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
