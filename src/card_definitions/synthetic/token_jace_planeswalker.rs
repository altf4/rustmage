pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(-1, TargetPlan::NONE, &[Instruction::surveil(1)]),
        ActivatedAbility::loyalty(-3, TargetPlan::NONE, &[Instruction::draw(1)]),
    ],
    deck_limit: None,
    ..CardRules::EMPTY
};
