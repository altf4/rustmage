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
                Instruction::draw(1),
                Instruction::ChooseObjects {
                    kind: EffectChoiceKind::ExileFromHandOrControlledPermanent,
                    players: PlayerSet::Opponent,
                    filter: SacrificeFilter::ANY,
                    amount: AmountValue::Fixed(1),
                    optional_skip: None,
                },
            ],
        ),
        loyalty(
            -3,
            one(TargetRule::CREATURE_OR_PLANESWALKER),
            &[Instruction::DESTROY],
        ),
        loyalty(
            -8,
            TargetPlan::NONE,
            &[Instruction::LoseGame(
                PlayerSet::OpponentsWithoutControlledPermanents(&[
                    ControlledPermanentFilter {
                        all_kinds: CREATURE_KIND,
                        legendary: true,
                        ..ControlledPermanentFilter::ANY
                    },
                    ControlledPermanentFilter {
                        all_kinds: PLANESWALKER_KIND,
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
