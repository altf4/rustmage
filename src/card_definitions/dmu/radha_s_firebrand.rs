pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksDefendingPlayer,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::DEFENDING_CREATURE,
            predicate: &TargetPredicate::PowerLessThanSourcePower,
        }),
        program: &[Instruction::prevent_blocking(Subject::Targets)],
    }],
    activated: &[ActivatedAbility {
        once_per_turn: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Red])),
            &[Instruction::grow(Subject::Source, 2, 2)],
        )
    }],
    extras: &CardExtras {
        activation_generic_reductions: &[(
            0,
            ActivationGenericReduction::Stat {
                value: StatValue::ControllerDomain,
                multiplier: 1,
            },
        )],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
