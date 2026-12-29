// Direct typed behavior from pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 5,
            colored: [0, 0, 0, 1, 0, 0],
            mana_component: true,

            exile_self: true,

            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateEmbalmedSourceCopy],
        cycling: false,
        sorcery: true,
        once_per_turn: false,
        exhaust: false,
    }],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::may_sacrifice_remembering(
                    SacrificeFilter::OTHER_CREATURE,
                    SacrificeValue::Power { double_for: None },
                    1,
                ),
                Instruction::Reflexive { ability: 1 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::Any),
            program: &[Instruction::Damage(AmountValue::SacrificeCostPower)],
        },
    ],
    ..CardRules::EMPTY
};
