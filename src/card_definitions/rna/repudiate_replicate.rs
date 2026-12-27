pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    extras: &CardExtras {
        split_faces: Some([
            Card::from_catalogue_id(11374),
            Card::from_catalogue_id(11375),
        ]),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
