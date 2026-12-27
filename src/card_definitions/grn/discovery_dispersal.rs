pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    extras: &CardExtras {
        split_faces: Some([Card(11517), Card(11518)]),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
