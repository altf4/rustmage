const fn loyalty(
    amount: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            loyalty: Some(amount),
            ..ActivationCost::ZERO
        },
        targets,
        program,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: true,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        loyalty(
            1,
            TargetPlan::NONE,
            &[
                Instruction::Draw(PlayerSet::Controller, 1),
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::ExileFromHandOrControlledPermanent,
                    players: PlayerSet::Opponent,
                    filter: SacrificeFilter {
                        keywords: Keywords::NONE,
                        source_only: false,
                        kinds: 0,
                        nonland: false,
                        other: false,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                        subtype: None,
                    },
                    amount: 1,
                    optional_skip: None,
                },
            ],
        ),
        loyalty(-3, one(object(1 | 64)), &[Instruction::Destroy]),
        loyalty(
            -8,
            TargetPlan::NONE,
            &[Instruction::LoseGame(
                PlayerSet::OpponentsWithoutControlledPermanents(&[
                    ControlledPermanentFilter {
                        all_kinds: 1,
                        legendary: true,
                        ..ControlledPermanentFilter::ANY
                    },
                    ControlledPermanentFilter {
                        all_kinds: 64,
                        legendary: true,
                        ..ControlledPermanentFilter::ANY
                    },
                ]),
            )],
        ),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::InheritOtherPlaneswalkerLoyaltyAbilities],
    }],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
