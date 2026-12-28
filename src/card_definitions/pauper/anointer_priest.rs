pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::FilteredEntersYou(EntryPredicate::CreatureToken),
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        guard: ActivationGuard::Always,
        cycling: false,
        cost: ActivationCost {
            generic: 3,
            colored: [1, 0, 0, 0, 0, 0],
            mana_component: true,
            exile_self: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateEmbalmedSourceCopy],
        sorcery: true,
        once_per_turn: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
