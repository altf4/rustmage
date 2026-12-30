pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec {
                min: 0,
                ..TargetSpec::one(TargetRule::graveyard(
                    CREATURE_KIND | PLANESWALKER_KIND,
                    TargetRelation::Any,
                ))
            },
            TargetSpec {
                min: 0,
                ..TargetSpec::one(TargetRule::CREATURE_OR_PLANESWALKER)
            },
        ]),
        &[
            Instruction::return_targets(ReturnSpec::YOUR_CONTROL),
            Instruction::SelectGroup(1),
            Instruction::DESTROY,
            Instruction::ExileResolvingSpell,
        ],
    ),
    extras: &CardExtras {
        self_cast_guard: StepGuard::at_least(
            StatValue::LegendaryCreaturesOrPlaneswalkersYouControl,
            1,
        ),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
