// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[
        ActivatedAbility::tap(&[
            Instruction::AddMana(ManaProduction::any_color(1)),
            Instruction::put_counters(Subject::Source, CounterKind::Nest, 1),
        ]),
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    sacrifice: true,
                    ..ActivationCost::TAP
                },
                &[Instruction::CreateTokens {
                    players: PlayerSet::Controller,
                    token: Card::from_catalogue_id(5678),
                    amount: AmountValue::SourceTotalCounters,
                    tapped: false,
                }],
            )
        },
    ],
    ..CardRules::EMPTY
};
