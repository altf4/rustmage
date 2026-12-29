// Full Oracle and pinned XMage reviewed; typed costs, events and keyword contracts.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::REACH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfCycled,
        targets: TargetPlan::up_to(
            1,
            TargetRule::ManaValueExactly {
                base: &TargetRule::ARTIFACT_OR_ENCHANTMENT,
                amount: AmountValue::ChosenX,
                value: None,
            },
        ),
        program: &[Instruction::DESTROY],
    }],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Hand,
        cycling: true,
        cost: ActivationCost {
            colored: [0, 0, 0, 0, 2, 0],
            mana_component: true,
            discard: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ActivationX, Instruction::draw(1)],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
