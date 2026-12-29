const EXILE_ALL: ActivatedAbility = ActivatedAbility::untargeted(
    ActivationCost {
        exile_self: true,
        ..ActivationCost::mana(generic(1))
    },
    &[Instruction::ExileGraveyard(PlayerSet::Each)],
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::mana(generic(1))
            },
            targets: one(TargetRule::graveyard(0, TargetRelation::Any)),
            program: &[Instruction::EXILE],
            ..EXILE_ALL
        },
        EXILE_ALL,
    ],
    ..CardRules::EMPTY
};
