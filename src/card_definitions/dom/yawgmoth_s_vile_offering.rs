pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec {
                min: 0,
                ..TargetSpec::one(TargetRule::Object {
                    zone: TargetZone::Graveyard,
                    relation: -1,
                    kinds: 1 | PLANESWALKER_KIND as u8,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                })
            },
            TargetSpec {
                min: 0,
                ..TargetSpec::one(object(1 | PLANESWALKER_KIND as u8))
            },
        ]),
        &[
            Instruction::ReturnTargets(ReturnSpec::YOUR_CONTROL),
            Instruction::SelectGroup(1),
            Instruction::Destroy,
            Instruction::ExileResolvingSpell,
        ],
    ),
    extras: &CardExtras {
        self_cast_guard: StepGuard::Expression {
            value: StatValue::LegendaryCreaturesOrPlaneswalkersYouControl,
            minimum: Some(1),
            maximum: None,
        },
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
