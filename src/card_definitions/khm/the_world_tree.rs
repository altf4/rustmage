const TAP: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::AddMana(ManaProduction::Fixed([
        0, 0, 0, 0, 1, 0,
    ]))],
    sorcery: false,
    cycling: false,
    once_per_turn: false,
    exhaust: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[
        TAP,
        ActivatedAbility {
            cost: ActivationCost {
                colored: [2, 2, 2, 2, 2, 0],
                mana_component: true,
                tap: true,
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::Search(SearchSpec {
                filter: SearchFilter::Subtype("God"),
                maximum: u64::MAX,
                destination: SearchDestination::Battlefield,
                tapped: false,
                reveal: false,
            })],
            ..TAP
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ConditionalControlledPermanentTapMana {
                kinds: 2,
                condition: StatValue::AtLeast {
                    value: &StatValue::CONTROLLER_LANDS,
                    minimum: 6,
                },
                production: ManaProduction::Choice {
                    mask: 31,
                    amount: 1,
                },
            },
        ],
    }],
    ..CardRules::EMPTY
};
