pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::REACH,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                CreatureFilter {
                    subtype: Some("Vehicle"),
                    ..CreatureFilter::YOURS
                },
                Keywords::REACH.union(Keywords::VIGILANCE),
            )),
            StaticAbilityFragment::CreatureGroupBonus {
                filters: &[CreatureFilter {
                    subtype: Some("Vehicle"),
                    ..CreatureFilter::YOURS
                }],
                stats: Stats {
                    power: 1,
                    toughness: 1,
                },
            },
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::FirstCombatPhase,
            event: &TriggerCondition::CrewedVehicleAttacks,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayMana {
                cost: ManaCost {
                    colored: [0, 0, 0, 1, 1, 0],
                    generic: 1,
                },
                skip: 1,
            },
            Instruction::AdditionalCombat,
        ],
    }],
    ..CardRules::EMPTY
};
