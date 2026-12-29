pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(generic(1))
            },
            TargetPlan::up_to(1, TargetRule::graveyard(0, TargetRelation::Any)),
            &[Instruction::EXILE, Instruction::draw(1)],
        ),
        ActivatedAbility {
            origin: ActivationOrigin::Graveyard,
            ..ActivatedAbility::untargeted(
                ActivationCost {
                    exile_self: true,
                    ..ActivationCost::mana(generic(1))
                },
                &[Instruction::AddMana(ManaProduction::any_color(1))],
            )
        },
    ],
    ..CardRules::EMPTY
};
