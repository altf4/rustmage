pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    extras: &CardExtras {
        split_faces: Some([Card(16531), Card(16532)]),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
