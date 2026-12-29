pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::RequireAllBlockersForTargets { group: 0 }],
    ),
    ..CardRules::EMPTY
};
