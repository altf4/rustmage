pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Spell),
        &[
            Instruction::Counter,
            Instruction::Draw(PlayerSet::TargetController, AmountValue::Fixed(1)),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
