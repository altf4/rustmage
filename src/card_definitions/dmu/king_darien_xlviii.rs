const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);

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
            cost: ActivationCost::mana(ManaCost::with_symbols(
                3,
                &[ChoiceColor::White, ChoiceColor::Green],
            )),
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
                BattlefieldGroup::YOUR_CREATURE_TOKENS,
                BattlefieldGroupEffect::GrantAbilities(
                    Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
                ),
            )],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};
