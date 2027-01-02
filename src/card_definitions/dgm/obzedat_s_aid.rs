pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(PERMANENT_KINDS)),
        &[Instruction::return_targets(ReturnSpec::OWNER)],
    ),
    ..CardRules::EMPTY
};
