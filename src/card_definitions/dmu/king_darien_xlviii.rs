const ABILITY: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost::ZERO,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    targets: TargetPlan::NONE,
    program: &[],
    cycling: false,
    exhaust: false,
    sorcery: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupBonus {
            filters: &[CreatureFilter::OTHER_YOURS],
            stats: Stats {
                power: 1,
                toughness: 1,
            },
        }],
    }],
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                colored: [1, 0, 0, 0, 1, 0],
                generic: 3,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            program: &[
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
                Instruction::create_tokens(Card(5318), 1),
            ],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::affect_group(
                BattlefieldGroup::Creatures(&[CreatureFilter {
                    tokens: Some(true),
                    ..CreatureFilter::YOURS
                }]),
                BattlefieldGroupEffect::GrantAbilities(
                    Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
                ),
            )],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};
