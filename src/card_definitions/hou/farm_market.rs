pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    extras: &CardExtras {
        split_faces: Some([
            Card::from_catalogue_id(17395),
            Card::from_catalogue_id(17396),
        ]),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
