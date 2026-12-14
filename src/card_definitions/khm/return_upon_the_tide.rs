pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Object {
            zone: TargetZone::Graveyard,
            kinds: 1,
            relation: 0,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        }),
        &[
            Instruction::CaptureEntryResult,
            Instruction::ReturnToBattlefield,
            Instruction::IfEntryResultSubtype {
                subtypes: &["Elf"],
                skip: 1,
            },
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(5310),
                amount: 2,
                tapped: false,
            },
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
