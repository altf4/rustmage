pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    extras: &CardExtras {
        split_faces: Some([
            Card::from_catalogue_id(11236),
            Card::from_catalogue_id(11237),
        ]),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
