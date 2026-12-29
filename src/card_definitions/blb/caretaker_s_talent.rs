pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::OncePerTurn(&TriggerCondition::TokensEnterYou),
            targets: TargetPlan::NONE,
            program: &[Instruction::draw(1)],
        },
        TriggeredAbility {
            condition: TriggerCondition::BecomesClassLevel(2),
            targets: one(TargetRule::Filtered {
                base: &TargetRule::your_permanent(0),
                predicate: &TargetPredicate::Token,
            }),
            program: &[Instruction::CreateCopyToken {
                subject: Subject::Targets,
                amount: 1,
            }],
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 3,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::ConditionalCreatureModifier {
            condition: StatValue::SourceClassLevelAtLeast(3),
            modifier: StaticModifier {
                own_turn: false,
                requires_life_gain: false,
                filter: CreatureFilter {
                    tokens: Some(true),
                    ..CreatureFilter::YOURS
                },
                stats: Stats {
                    power: 2,
                    toughness: 2,
                },
            },
        }],
    }],
    activated: &[
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(1),
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            exhaust: false,
            sorcery: true,
            once_per_turn: false,
            cost: ActivationCost {
                colored: [1, 0, 0, 0, 0, 0],
                generic: 0,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::GainClassLevel(2)],
        },
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(2),
            origin: ActivationOrigin::Battlefield,
            cycling: false,
            exhaust: false,
            sorcery: true,
            once_per_turn: false,
            cost: ActivationCost {
                colored: [1, 0, 0, 0, 0, 0],
                generic: 3,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::GainClassLevel(3)],
        },
    ],
    ..CardRules::EMPTY
};
