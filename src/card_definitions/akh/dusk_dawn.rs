pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[]),
    extras: &CardExtras {
        split_faces: Some([Card(17565), Card(17566)]),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
