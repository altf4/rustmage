pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(TriggerCondition::LANDFALL, &[Instruction::gain_life(1)]),
        TriggeredAbility {
            condition: TriggerCondition::BecomesClassLevel(3),
            targets: one(TargetRule::your_permanent(LAND_KIND)),
            program: &[Instruction::AnimateTargetsWithAbility {
                spec: AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Unchanged,
                    base: None,
                    keywords: Keywords::HASTE,
                    duration: AnimationDuration::Permanent,
                },
                kind: crate::engine::SelfGrantedAbilityKind::ControllerLandStats,
            }],
        },
    ],
    activated: &[
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(1),
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green])),
                &[Instruction::GainClassLevel(2)],
            )
        },
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(2),
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Green])),
                &[Instruction::GainClassLevel(3)],
            )
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ConditionalAdditionalLandPlays {
            condition: StatValue::SourceClassLevelAtLeast(2),
            amount: 1,
        }],
    }],

    ..CardRules::EMPTY
};
