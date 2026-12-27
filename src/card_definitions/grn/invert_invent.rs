pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    extras: &CardExtras {
        split_faces: Some([Card(11533), Card(11534)]),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
