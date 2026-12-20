pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[
            Instruction::ExileNonlandFromRevealedHandOrGraveyard,
            Instruction::GrantExiledResultAnyColorCastWhileExiled,
        ],
    ),
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost {
                colored: [0, 1, 3, 0, 0, 0],
                generic: 0,
            },
            ManaCost {
                colored: [0, 2, 2, 0, 0, 0],
                generic: 0,
            },
            ManaCost {
                colored: [0, 3, 1, 0, 0, 0],
                generic: 0,
            },
            ManaCost {
                colored: [0, 4, 0, 0, 0, 0],
                generic: 0,
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
