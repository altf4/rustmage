const LOYALTY: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost {
        loyalty: Some(1),
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: true,
    once_per_turn: false,
    cycling: false,
    exhaust: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::OpponentActivatedPermanentKindsProhibited(16)],
    }],
    activated: &[
        ActivatedAbility {
            targets: TargetPlan::up_to(
                1,
                TargetRule::Filtered {
                    base: &object(16),
                    predicate: &TargetPredicate::WithoutKinds(1),
                },
            ),
            program: &[Instruction::AnimateTargetsWithManaValueBaseUntilNextTurn],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-2),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::ChooseOwnedExiledOrOutsideCardToHand(
                SearchFilter::Artifact,
            )],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
