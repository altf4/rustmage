const PROTECT: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cycling: false,
    once_per_turn: false,
    sorcery: false,
    exhaust: false,
    cost: ActivationCost {
        colored: [1, 0, 0, 0, 1, 0],
        mana_component: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::GrantKeywords {
        subject: Subject::Source,
        keywords: Keywords::INDESTRUCTIBLE,
    }],
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCreatureDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnSourceAsCreatureAura { activation: 1 }],
    }],
    activated: &[
        PROTECT,
        ActivatedAbility {
            program: &[Instruction::GrantKeywords {
                subject: Subject::Attached,
                keywords: Keywords::INDESTRUCTIBLE,
            }],
            ..PROTECT
        },
    ],
    extras: &CardExtras {
        self_granted_activation_templates: &[1],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
