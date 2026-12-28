// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    extras: &CardExtras {
        split_faces: Some([
            Card::from_catalogue_id(17612),
            Card::from_catalogue_id(17613),
        ]),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
