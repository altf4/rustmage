pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersOrAttacks,
        targets: TargetPlan::up_to(1, TargetRule::graveyard(0, TargetRelation::Any)),
        program: &[Instruction::Exile],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            generic: 1,
            colored: [1, 0, 0, 0, 0, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::StatAtLeast {
            value: StatValue::DistinctControlledCreaturePowers,
            minimum: 3,
        },
        sorcery: false,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ChooseColor,
            Instruction::GrantChosenColorHexproof(Subject::Source),
            Instruction::CannotBeBlockedByChosenColor(Subject::Source),
        ],
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
