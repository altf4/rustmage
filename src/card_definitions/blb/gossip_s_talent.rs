pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_CREATURE_ENTERS,
            &[Instruction::surveil(1)],
        ),
        TriggeredAbility {
            condition: TriggerCondition::When {
                guard: StepGuard::ClassLevelAtLeast(2),
                event: &TriggerCondition::YouAttack,
            },
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Filtered {
                    base: &TargetRule::CREATURE,
                    predicate: &TargetPredicate::Attacking,
                },
                predicate: &TargetPredicate::PowerAtMost(3),
            }),
            program: &[Instruction::cannot_be_blocked(Subject::Targets)],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::When {
                guard: StepGuard::ClassLevelAtLeast(3),
                event: &TriggerCondition::YOUR_CREATURE_COMBAT_DAMAGE_TO_PLAYER,
            },
            &[
                Instruction::may_if(OptionalCondition::CombatDamageDealerOnBattlefield, 1),
                Instruction::BlinkCombatDamageDealer,
            ],
        ),
    ],
    activated: &[
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(1),
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Blue])),
                &[Instruction::GainClassLevel(2)],
            )
        },
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(2),
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Blue])),
                &[Instruction::GainClassLevel(3)],
            )
        },
    ],
    ..CardRules::EMPTY
};
