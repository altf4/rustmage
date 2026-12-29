pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            kinds: CREATURE_KIND,
            tapped: true,
            ..ObjectTarget::ANY
        })),
        &[Instruction::DESTROY],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(4562)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
