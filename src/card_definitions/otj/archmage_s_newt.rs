const GRAVEYARD_TARGET: TargetRule = TargetRule::in_your_graveyard(INSTANT_OR_SORCERY);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        targets: one(GRAVEYARD_TARGET),
        program: &[
            Instruction::If {
                guard: StepGuard::SourceSaddled,
                skip: 2,
            },
            Instruction::GrantGraveyardCast(GraveyardCastKind::FlashbackZero),
            Instruction::Skip(1),
            Instruction::GrantGraveyardCast(GraveyardCastKind::Flashback),
        ],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        exhaust: false,
        guard: ActivationGuard::Always,
        cost: ActivationCost::ZERO,
        targets: TargetPlan::NONE,
        program: &[Instruction::BecomeSaddled { minimum: 3 }],
        sorcery: true,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
