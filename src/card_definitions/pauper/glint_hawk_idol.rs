pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_OTHER_ARTIFACT_ENTERS,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::May { skip: 1 },
            Instruction::AnimateSource(AnimationSpec {
                artifact: true,
                creature_types: AnimationCreatureTypes::Named(&["Bird"]),
                base: Some((2, 2)),
                keywords: Keywords::FLYING,
                duration: AnimationDuration::EndOfTurn,
            }),
        ],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 0,
            colored: [1, 0, 0, 0, 0, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: TargetPlan::NONE,
        program: &[Instruction::AnimateSource(AnimationSpec {
            artifact: true,
            creature_types: AnimationCreatureTypes::Named(&["Bird"]),
            base: Some((2, 2)),
            keywords: Keywords::FLYING,
            duration: AnimationDuration::EndOfTurn,
        })],
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
