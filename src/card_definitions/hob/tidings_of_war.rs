pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ensure_army(Card::GoblinArmyToken),
            Instruction::IfCastFromGraveyard { skip: 2 },
            Instruction::amass(&["Goblin"], 3),
            Instruction::Skip(1),
            Instruction::amass(&["Goblin"], 1),
        ],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost {
            colored: [0, 0, 0, 1, 0, 0],
            generic: 3,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
