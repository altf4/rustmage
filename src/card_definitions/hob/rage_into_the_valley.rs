pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::NONE),
        &[
            Instruction::draw(1),
            Instruction::lose_life(1),
            Instruction::ensure_army(Card::GoblinArmyToken),
            Instruction::amass(&["Goblin"], 2),
        ],
    ),
    ..CardRules::EMPTY
};
