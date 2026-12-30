pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    keywords: Keywords::HEXPROOF,
    activated: &[
        ActivatedAbility::loyalty(2, TargetPlan::NONE, &[Instruction::lose_and_gain_life(3)]),
        ActivatedAbility::loyalty(
            0,
            TargetPlan::NONE,
            &[
                Instruction::draw(2),
                Instruction::may_for(PlayerSet::Opponent, 1),
                Instruction::ArrangeLibrary {
                    player: PlayerSet::Opponent,
                    operation: LibraryArrangement::Scry,
                    amount: AmountValue::Fixed(1),
                },
            ],
        ),
        ActivatedAbility::loyalty(
            -3,
            one(object(CREATURE_KIND | ENCHANTMENT_KIND)),
            &[
                Instruction::ExileTargetRememberSpiritCopy,
                Instruction::CreateRememberedCopies,
            ],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 6,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
