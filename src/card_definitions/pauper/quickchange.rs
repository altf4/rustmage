pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::ChooseTargetColorsUntilEndTurn,
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
