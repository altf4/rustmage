pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(2))
            },
            &[
                Instruction::exile_and_play_this_turn(1),
                Instruction::put_counters(Subject::Source, CounterKind::Brick, 1),
            ],
        ),
        ActivatedAbility {
            guard: ActivationGuard::SourceCounterAtLeast {
                kind: CounterKind::Brick,
                minimum: 3,
            },
            ..ActivatedAbility::tap(&[Instruction::ExileTopLibrary {
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(1),
                result: LibraryExile::PlayFreeThisTurn,
            }])
        },
    ],
    ..CardRules::EMPTY
};
