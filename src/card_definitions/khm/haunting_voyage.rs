pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ChooseCreatureType,
            Instruction::IfSpellWasForetold { skip: 2 },
            Instruction::ReturnChosenCreatureTypeFromGraveyard,
            Instruction::Skip(1),
            Instruction::ReturnUpToChosenCreatureTypeFromGraveyard(2),
        ],
    ),
    extras: &CardExtras {
        foretell_cost: Some(ManaCost {
            generic: 5,
            colored: [0, 0, 2, 0, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
