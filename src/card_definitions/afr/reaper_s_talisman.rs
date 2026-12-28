pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::EquippedAttacks,
            targets: TargetPlan::NONE,
            program: &[Instruction::GrantKeywords {
                subject: Subject::Attached,
                keywords: Keywords::DEATHTOUCH,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::EquippedAttacksAlone,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::LoseLife(PlayerSet::EventPlayer, AmountValue::Fixed(2)),
                Instruction::gain_life(2),
            ],
        },
    ],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::creature_you_control()),
        program: &[Instruction::AttachSource],
        sorcery: true,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],

    ..CardRules::EMPTY
};
