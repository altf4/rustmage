// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    extras: &CardExtras {
        split_faces: Some([
            Card::from_catalogue_id(17644),
            Card::from_catalogue_id(17645),
        ]),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
