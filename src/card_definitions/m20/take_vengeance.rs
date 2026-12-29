pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object(ObjectTarget {
            kinds: 1,
            tapped: true,
            ..ObjectTarget::ANY
        })),
        &[Instruction::Destroy],
    ),
    ..CardRules::EMPTY
};
