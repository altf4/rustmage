pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(3),
            Instruction::discard(2),
            Instruction::AddMana(ManaProduction::Fixed([0, 2, 0, 3, 0, 0])),
        ],
    ),
    ..CardRules::EMPTY
};
