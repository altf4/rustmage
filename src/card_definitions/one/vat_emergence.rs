pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::graveyard(1, TargetRelation::Any)),
        &[
            Instruction::return_targets(ReturnSpec::YOUR_CONTROL),
            Instruction::Proliferate(AmountValue::Fixed(1)),
        ],
    ),
    ..CardRules::EMPTY
};
