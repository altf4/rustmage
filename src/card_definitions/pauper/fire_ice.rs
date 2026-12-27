pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    extras: &CardExtras {
        split_faces: Some([Card(16540), Card(16541)]),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
