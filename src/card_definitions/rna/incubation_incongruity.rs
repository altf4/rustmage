pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    extras: &CardExtras {
        split_faces: Some([
            Card::from_catalogue_id(11358),
            Card::from_catalogue_id(11359),
        ]),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
