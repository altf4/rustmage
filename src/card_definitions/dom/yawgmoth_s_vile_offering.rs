pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec {
                min: 0,
                ..TargetSpec::one(TargetRule::graveyard(
                    1 | PLANESWALKER_KIND,
                    TargetRelation::Any,
                ))
            },
            TargetSpec {
                min: 0,
                ..TargetSpec::one(object(1 | PLANESWALKER_KIND))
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
