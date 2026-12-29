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
        foretell_cost: Some(ManaCost::with_symbols(5, &[ChoiceColor::Black; 2])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
