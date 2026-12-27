pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    extras: &CardExtras {
        split_faces: Some([
            Card::from_catalogue_id(11180),
            Card::from_catalogue_id(11181),
        ]),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
