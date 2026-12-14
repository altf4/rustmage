pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokens {
                token: Card::from_catalogue_id(5616),
                amount: 2,
                tapped: false,
            },
            Instruction::ExtraTurn {
                power_up_prohibited: false,
            },
            Instruction::ExileResolvingSpell,
        ],
    ),
    extras: &CardExtras {
        foretell_cost: Some(ManaCost {
            generic: 4,
            colored: [0, 2, 0, 0, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
