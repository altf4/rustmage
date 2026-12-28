pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    extras: &CardExtras {
        split_faces: Some([Card(17568), Card(17569)]),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
