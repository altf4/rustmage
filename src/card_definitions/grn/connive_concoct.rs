pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    extras: &CardExtras {
        split_faces: Some([Card(11509), Card(11510)]),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
