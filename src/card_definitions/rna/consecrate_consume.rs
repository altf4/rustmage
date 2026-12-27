pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    extras: &CardExtras {
        split_faces: Some([
            Card::from_catalogue_id(11333),
            Card::from_catalogue_id(11334),
        ]),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
