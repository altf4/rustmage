const PROTECT: &[Instruction] = &[Instruction::GrantPermanentsThisTurn(
    Keywords::INDESTRUCTIBLE,
)];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::TRAMPLE,
    activated: &[
        ActivatedAbility::untargeted(ActivationCost::mana(generic(5)), PROTECT),
        ActivatedAbility {
            origin: ActivationOrigin::Graveyard,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    exile_self: true,
                    ..ActivationCost::mana(generic(5))
                },
                PROTECT,
            )
        },
    ],
    ..CardRules::EMPTY
};
