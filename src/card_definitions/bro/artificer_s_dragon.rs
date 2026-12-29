pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING,
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                mana_component: true,
                colored: [0, 0, 0, 1, 0, 0],
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::grow_group(
                BattlefieldGroup::ControlledPermanents(&[ControlledPermanentFilter {
                    all_kinds: CREATURE_KIND | ARTIFACT_KIND,
                    ..ControlledPermanentFilter::ANY
                }]),
                1,
                0,
            )],
            sorcery: false,
            once_per_turn: false,
            exhaust: false,
            cycling: false,
        },
        ActivatedAbility::unearth(ManaCost {
            generic: 3,
            colored: [0, 0, 0, 2, 0, 0],
        }),
    ],
    ..CardRules::EMPTY
};
