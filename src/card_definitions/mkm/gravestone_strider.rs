pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    activated: &[
        ActivatedAbility {
            once_per_turn: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(generic(1)),
                &[Instruction::AddMana(ManaProduction::any_color(1))],
            )
        },
        ActivatedAbility {
            origin: ActivationOrigin::Graveyard,
            ..ActivatedAbility::battlefield(
                ActivationCost {
                    exile_self: true,
                    ..ActivationCost::mana(generic(2))
                },
                one(TargetRule::graveyard(0, TargetRelation::Any)),
                &[Instruction::EXILE],
            )
        },
    ],
    ..CardRules::EMPTY
};
