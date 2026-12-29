pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::damage_players(PlayerSet::Opponent, 2),
            Instruction::scry(2),
        ],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        guard: ActivationGuard::Always,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: false,
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            exile_self: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::LAND),
        program: &[Instruction::GrantLandManaChoiceUntilSourceCast {
            colors: (1 << 1) | (1 << 2) | (1 << 3),
        }],
    }],
    ..CardRules::EMPTY
};
