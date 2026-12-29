pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::search(SearchSpec::reveal_to_hand(
            SearchFilter::Subtype("Equipment"),
            1,
        ))]),
        TriggeredAbility {
            condition: TriggerCondition::When {
                guard: StepGuard::ClassLevelAtLeast(3),
                event: &TriggerCondition::ControlledCreatureAttacks,
            },
            targets: TargetPlan::up_to(1, TargetRule::CREATURE),
            program: &[Instruction::RequireSubjectCombat {
                subject: Subject::Targets,
                requirement: CombatRequirement::BlockEventAttacker,
                duration: CombatRequirementDuration::ThisCombat,
            }],
        },
    ],
    activated: &[
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(1),
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(
                    1,
                    &[ChoiceColor::White, ChoiceColor::Red],
                )),
                &[Instruction::GainClassLevel(2)],
            )
        },
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(2),
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(
                    3,
                    &[ChoiceColor::White, ChoiceColor::Red],
                )),
                &[Instruction::GainClassLevel(3)],
            )
        },
    ],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::EquipActivationReductionIf {
            amount: 2,
            condition: StatValue::SourceClassLevelAtLeast(2),
        }],
    }],

    ..CardRules::EMPTY
};
