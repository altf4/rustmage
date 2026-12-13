const YOUR_CREATURES: CreatureFilter = CreatureFilter {
    relation: 0,
    other: false,
    subtype: None,
    keyword: Keywords::NONE,
    attacking: false,
    tokens: None,
    artifact: false,
};
const OTHERS: CreatureFilter = CreatureFilter {
    other: true,
    ..YOUR_CREATURES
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
            Instruction::UntapCreatures(YOUR_CREATURES),
            Instruction::ChooseObjects {
                kind: EffectChoiceKind::TapAnyUntappedPermanents,
                players: PlayerSet::Controller,
                amount: 0,
                optional_skip: None,
                filter: SacrificeFilter {
                    kinds: 1,
                    keywords: Keywords::NONE,
                    source_only: false,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
            },
        ],
    }],
    ..CardRules::EMPTY
};
