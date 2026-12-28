pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::OtherArtifactEntersYou,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::Grow {
                subject: Subject::Source,
                power: 1,
                toughness: 1,
            },
            Instruction::GrantKeywords {
                subject: Subject::Source,
                keywords: Keywords::CANT_BE_BLOCKED,
            },
        ],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        guard: ActivationGuard::Always,
        cycling: true,
        cost: ActivationCost {
            generic: 0,
            colored: [1, 0, 0, 0, 0, 0],
            mana_component: true,
            alternatives: &[ManaCost {
                generic: 0,
                colored: [0, 1, 0, 0, 0, 0],
            }],
            discard: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        sorcery: false,
        once_per_turn: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
