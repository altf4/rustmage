pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    activated: &[
        ActivatedAbility::tap(&[Instruction::surveil(1)]),
        ActivatedAbility {
            origin: ActivationOrigin::Graveyard,
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost {
                    exile_self: true,
                    ..ActivationCost::mana(ManaCost::with_symbols(
                        2,
                        &[
                            ChoiceColor::White,
                            ChoiceColor::White,
                            ChoiceColor::Blue,
                            ChoiceColor::Blue,
                            ChoiceColor::Green,
                            ChoiceColor::Green,
                        ],
                    ))
                },
                TargetPlan::up_to(
                    usize::MAX,
                    TargetRule::Grouped {
                        base: &TargetRule::in_your_graveyard(ARTIFACT_KIND),
                        constraint: TargetGroupConstraint::TotalManaValueAtMost(10),
                    },
                ),
                &[Instruction::return_targets(ReturnSpec::OWNER)],
            )
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                CreatureFilter::YOURS,
                Keywords::VIGILANCE,
            )),
            StaticAbilityFragment::ControlledCreatureActivation(0),
        ],
    }],
    ..CardRules::EMPTY
};
