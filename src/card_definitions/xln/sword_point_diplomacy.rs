pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::RevealTopOpponentMayPayLifeOrHand { count: 3, life: 3 }],
    ),
    ..CardRules::EMPTY
};
