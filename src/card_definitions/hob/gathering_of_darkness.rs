pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(1, TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[
            Instruction::RETURN_TO_HAND,
            Instruction::ensure_army(Card::GoblinArmyToken),
            Instruction::amass(&["Goblin"], 3),
        ],
    ),
    ..CardRules::EMPTY
};
