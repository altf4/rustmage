pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        &[
            Instruction::CaptureEntryResult,
            Instruction::return_targets(ReturnSpec::OWNER),
            Instruction::IfEntryResultSubtype {
                subtypes: &["Elf"],
                skip: 1,
            },
            Instruction::create_tokens(Card::from_catalogue_id(5310), 2),
        ],
    ),
    extras: &CardExtras {
        foretell_cost: Some(ManaCost::with_symbols(3, &[ChoiceColor::Black])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
