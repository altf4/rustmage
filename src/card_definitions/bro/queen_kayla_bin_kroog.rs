pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(4))
            },
            &[
                Instruction::Discard {
                    players: PlayerSet::Controller,
                    amount: DiscardAmount::Hand,
                    remember: Some(DiscardResult::Cards),
                },
                Instruction::Draw(PlayerSet::Controller, AmountValue::MovedCount),
                Instruction::ReturnDiscardedByManaValue {
                    kinds: CREATURE_KIND | ARTIFACT_KIND,
                    minimum: 1,
                    maximum: 3,
                },
            ],
        )
    }],
    ..CardRules::EMPTY
};
