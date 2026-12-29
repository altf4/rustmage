const OTHERS: CreatureFilter = CreatureFilter {
    other: true,
    ..CreatureFilter::YOURS
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::CreatureGroupTapStateBonus {
                filters: &[OTHERS],
                tapped: Stats {
                    power: 1,
                    toughness: 0,
                },
                untapped: Stats {
                    power: 0,
                    toughness: 0,
                },
            }],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::CreatureGroupTapStateBonus {
                filters: &[OTHERS],
                tapped: Stats {
                    power: 0,
                    toughness: 0,
                },
                untapped: Stats {
                    power: 0,
                    toughness: 1,
                },
            }],
        },
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttackDeclared {
            minimum: 1,
            power_min: None,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::UNTAP,
            ),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::TapAnyUntappedPermanents,
                players: PlayerSet::Controller,
                amount: AmountValue::Fixed(0),
                optional_skip: None,
                filter: SacrificeFilter::CREATURE,
            },
        ],
    }],
    ..CardRules::EMPTY
};
