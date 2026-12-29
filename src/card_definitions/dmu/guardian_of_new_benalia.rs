pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::EnlistBonus,
            targets: TargetPlan::NONE,
            program: &[Instruction::ResolveEnlistBonus],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfEnlists,
            targets: TargetPlan::NONE,
            program: &[Instruction::scry(2)],
        },
    ],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::INDESTRUCTIBLE,
            },
            Instruction::Tap(Subject::Source),
        ],
        guard: ActivationGuard::Always,
        exhaust: false,
        cycling: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
