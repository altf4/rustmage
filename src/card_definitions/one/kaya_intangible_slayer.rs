const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::loyalty(0), &[])
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::HEXPROOF,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::loyalty(2),
            program: &[
                Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(3)),
                Instruction::gain_life(3),
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            program: &[
                Instruction::draw(2),
                Instruction::may_for(PlayerSet::Opponent, 1),
                Instruction::ArrangeLibrary {
                    player: PlayerSet::Opponent,
                    operation: LibraryArrangement::Scry,
                    amount: AmountValue::Fixed(1),
                },
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-3),
            targets: one(object(CREATURE_KIND | ENCHANTMENT_KIND)),
            program: &[
                Instruction::ExileTargetRememberSpiritCopy,
                Instruction::CreateRememberedCopies,
            ],
            ..LOYALTY
        },
    ],
    extras: &CardExtras {
        starting_loyalty: 6,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
