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
                Instruction::AddMana(ManaProduction::Choice {
                    mask: (1 << ChoiceColor::Red.index()) | (1 << ChoiceColor::Green.index()),
                    amount: 1,
                }),
                Instruction::GrantSpellsCastUncounterableThisTurn { kinds: 1 },
            ],
        ),
        loyalty(
            -2,
            TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::creature_you_control()),
                TargetSpec::one(TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 1,
                    relation: 1,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                }),
            ]),
            &[Instruction::Fight {
                source: 0,
                recipient: 1,
            }],
        ),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ControlledCreatureKindBonus {
            kinds: 1,
            other: false,
            stats: Stats {
                power: 1,
                toughness: 0,
            },
        }],
    }],
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
