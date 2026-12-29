const BLADE_BONUS: Stats = Stats {
    power: 3,
    toughness: 2,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ATTACHED_COMBAT_DAMAGE_TO_PLAYER,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::draw(1),
            Instruction::CastHandFreeUpTo(AmountValue::DamageEventAmount),
        ],
    }],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::AttachSource],
        sorcery: true,
        once_per_turn: false,
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::AttachmentStats(BLADE_BONUS)],
    }],
    ..CardRules::EMPTY
};
