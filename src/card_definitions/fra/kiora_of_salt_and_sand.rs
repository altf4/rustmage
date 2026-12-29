// Directly authored from the full pinned Oracle and XMage sources; gated pending integration.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::LoyaltyAbilityActivatedThisTurn,
            event: &TriggerCondition::YouAttack,
        },
        targets: one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::Attacking,
        }),
        program: &[
            Instruction::Untap(Subject::Targets),
            Instruction::cannot_be_blocked(Subject::Targets),
        ],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::ControlledPlaneswalkerActivation(0)],
    }],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost::loyalty(-8),
            &[Instruction::create_tokens(Card(5455), 1)],
        )
    }],
    ..CardRules::EMPTY
};
