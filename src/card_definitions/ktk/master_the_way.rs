pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::draw(1),
            Instruction::damage_amount(AmountValue::Stat(StatValue::ControllerHandSize)),
        ],
    ),
    ..CardRules::EMPTY
};
