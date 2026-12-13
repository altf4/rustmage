pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::ChosenX,
                minimum: 1,
                skip: 5,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::ChosenX,
                minimum: 2,
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::IfAmountAtLeast {
                value: AmountValue::ChosenX,
                minimum: 4,
                skip: 2,
            },
            Instruction::Scry(1),
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::IfAmountAtLeast {
                value: AmountValue::ChosenX,
                minimum: 2,
                skip: 7,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::ChosenX,
                minimum: 3,
                skip: 1,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::ChosenX,
                minimum: 4,
                skip: 5,
            },
            Instruction::May { skip: 4 },
            Instruction::May { skip: 2 },
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnToHand,
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    kinds: 1,
                    keywords: Keywords::NONE,
                    source_only: false,
                    nonland: false,
                    other: false,
                    tokens: None,
                    subtype: None,
                    artifact_enchantment_or_token: false,
                },
                amount: 1,
                optional_skip: None,
            },
            Instruction::Skip(1),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::ReturnToHand,
                players: PlayerSet::Opponent,
                filter: SacrificeFilter {
                    kinds: 1,
                    keywords: Keywords::NONE,
                    source_only: false,
                    nonland: false,
                    other: false,
                    tokens: None,
                    subtype: None,
                    artifact_enchantment_or_token: false,
                },
                amount: 1,
                optional_skip: None,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::ChosenX,
                minimum: 3,
                skip: 1,
            },
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(8983),
                amount: 1,
                tapped: false,
            },
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
