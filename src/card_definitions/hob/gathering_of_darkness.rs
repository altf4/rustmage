pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(1, TargetRule::in_your_graveyard(1)),
        &[
            Instruction::ReturnToHand,
            Instruction::ensure_army(Card::GoblinArmyToken),
            Instruction::amass(&["Goblin"], 3),
        ],
    ),
    ..CardRules::EMPTY
};
