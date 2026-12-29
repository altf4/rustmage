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
        flashback_cost: Some(ManaCost::with_symbols(3, &[ChoiceColor::Red])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
