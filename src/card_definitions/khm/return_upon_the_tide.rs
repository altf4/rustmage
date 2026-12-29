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
        foretell_cost: Some(ManaCost {
            generic: 3,
            colored: [0, 0, 1, 0, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
