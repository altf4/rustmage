pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ensure_army(Card::GoblinArmyToken),
            Instruction::amass(&["Goblin"], 2),
        ],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(1867)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
