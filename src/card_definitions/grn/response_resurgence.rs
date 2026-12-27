pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    extras: &CardExtras {
        split_faces: Some([
            Card::from_catalogue_id(11482),
            Card::from_catalogue_id(11483),
        ]),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
